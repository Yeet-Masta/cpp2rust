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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false__
{
    base_:
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, u32) ; type Pointer = *mut (Vec<libc::c_char>, u32) ; type Reference = LvalueRef<(Vec<libc::c_char>, u32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, u32) ; type Pointer = *const (Vec<libc::c_char>, u32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, u32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args_1: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    args_2: RvalueRef<u64>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args_1 = args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *mut u64;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_1(__p, LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    args_2: RvalueRef<u32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args_1 = args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *mut u32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_2(__p, RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args_1: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args_1 = args_1.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_3(__p, LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args_1: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    args_2: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args_1 = args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_1(__p, LvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args_1: *const [libc::c_char; 4],
    args_2: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args_2 = args_2.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_2(__p, args_1 , LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_2_3(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, u32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, u32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_4(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, u32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, u32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_5(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args: LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_4(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    args: RvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___::constructor_1_5(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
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
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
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
pub unsafe fn __cpp2rust_copied_12(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, u32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_13(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_14(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_16(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_17(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_18(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, u32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, u32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, u32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, u32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_19(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_20(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, u32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, u32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_equal_to_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (&(*a)) == (&(*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: EmptyObject,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, u32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, u32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, Vec<libc::c_char>);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, u32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, u32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = ( * this ) . __node_ ; __cpp2rust_delete_10 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_11 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char_____std_pair_const_std_basic_string_char___std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        args_1: RvalueRef<u64>,
    ) {
        let args_0 = args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let args_1 = args_1.as_ptr() as *mut u64;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        pair_construct_22(
            &raw mut (*this).value,
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        args_1: RvalueRef<u32>,
    ) {
        let args_0 = args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let args_1 = args_1.as_ptr() as *mut u32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        pair_construct_23(
            &raw mut (*this).value,
            RvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args_0: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        args_1: RvalueRef<i32>,
    ) {
        let args_0 = args_0.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        let args_1 = args_1.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        pair_construct_24(
            &raw mut (*this).value,
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_4(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, u32)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, u32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, u32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, u32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, u32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_tree_next_26(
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
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_27(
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
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_28(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_29(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_28(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_30(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_28(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_31(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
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
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_29(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_30(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_30(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_29(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, u32)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, u32) {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__))
            .value as *mut (Vec<libc::c_char>, u32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_,
    > {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        (*this).__link_ = __cpp2rust_tree_next_26((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_26((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, u32);
    type Pointer = *mut (Vec<libc::c_char>, u32);
    type Reference = LvalueRef<(Vec<libc::c_char>, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { __link_ : std::ptr::null_mut() , }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, u32);
    type Pointer = *const (Vec<libc::c_char>, u32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_32(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, u32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_12 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; __cpp2rust_delete_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_14 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_32 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___unsigned_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, u32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_27 ( parent , ) ;
} return if std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_31 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___unsigned_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn emplace_45_class_std_basic_string_view_char__ref_unsigned_long ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) , args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: RvalueRef<u64 >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut u64  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_class_std_basic_string_view_char__ref_unsigned_long ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn emplace_45_class_std_basic_string_view_char__unsigned_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) , args_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: RvalueRef<u32 >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut u32  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_class_std_basic_string_view_char__unsigned_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn emplace_45_const_class_std_basic_string_view_char__ref_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) , args_0: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, args_1: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut i32  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_const_class_std_basic_string_view_char__ref_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_class_std_basic_string_view_char__ref_unsigned_long ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: RvalueRef<u64 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut u64  ; return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_class_std_basic_string_view_char__unsigned_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: RvalueRef<u32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut u32  ; return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_class_std_basic_string_view_char__ref_int ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___unsigned_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, u32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, u32)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___unsigned_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, u32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, u32)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, u32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, u32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, u32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_18 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___unsigned_int__std_less_void___value_compare {
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___unsigned_int__std_less_void___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ , }
impl std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_3: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_3 = 0 as libc::c_char);
                char_traits_eq_34(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_3),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        args_1: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) {
        let args_0 = args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let args_1 = args_1.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        pair_construct_35(
            &raw mut (*this).value,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args_0: *const [libc::c_char; 4],
        args_1: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let args_1 = args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        pair_construct_36(&raw mut (*this).value, args_0, LvalueRef::bind(args_1));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_4(
        this: *mut Self,
        args: LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>)>,
    ) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_1_5(
        this: *mut Self,
        args: RvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>)>,
    ) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_2_3(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = key.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace(&mut (*key), vec![0]));
            (&raw mut (*&raw mut (*this).value).1).write(vec![0]);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, Vec<libc::c_char>),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_37(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_38))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_39))[(first).wrapping_add(half)]
            as usize)
            < (n)
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if (first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_39))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) > { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ; let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ =   * this   ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *mut (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *const (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_ne_40(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *mut (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Vec<libc::c_char>) ; type Pointer = *const (Vec<libc::c_char>, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Vec<libc::c_char>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_basic_string_char__,
    equal_: std_equal_to_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_std_basic_string_char__  ; let equal =  equal.as_ptr() as *const std_equal_to_std_basic_string_char__  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_13 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_37 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let mut code : usize = StringHash::hash( &( * ((std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn emplace_49_class_std_basic_string_view_char__ref_const_class_std_basic_string_view_char__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ;   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_class_std_basic_string_view_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn emplace_49_const_char__ref_arr4arr_class_std_basic_string_view_char__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool) , args_0 : *const [ libc::c_char ; 4] , args_1: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args_1 =  args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ;   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_const_char__ref_arr4arr_class_std_basic_string_view_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , args_0 , LvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_class_std_basic_string_view_char__ref_const_class_std_basic_string_view_char__ref ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_char__ref_arr4arr_class_std_basic_string_view_char__ref ( this: LvalueRef<Const<Self>> , args_0 : *const [ libc::c_char ; 4] , args_1: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args_1 =  args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , args_0 , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_19 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_38: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_39: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub __base : std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_ , }
impl std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_5: std_hash_std_basic_string_char__ = ZeroInitialization::zero_init());temporary!(__tmp_6: std_equal_to_std_basic_string_char__ = ZeroInitialization::zero_init());temporary!(__tmp_7: CxxAllocator<(Vec<libc::c_char>, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_5 = <std_hash_std_basic_string_char__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_6 = <std_equal_to_std_basic_string_char__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_7 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut code : usize = StringHash::hash( &( * key )  ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___std_basic_string_char___ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_8: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_8 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_8 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        name,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(c"abc".as_ptr())
    );
    object!(
        cname,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(c"cde".as_ptr())
    );
    object!(g, CxxVector<f64>, |g| Constructor::construct(g, (3_usize,)));
    object!(p, (Vec<libc::c_char>, i32), |p| {
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_9 = 1);
            pair_construct_41(p, LvalueRef::bind(&mut name), RvalueRef::bind(&mut __tmp_9))
        }
    });
    object!(q, (Vec<libc::c_char>, u32), |q| {
        temporary!(__tmp_10: u64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_10 = ((g).size()) as u64);
            pair_construct_42(q, LvalueRef::bind(&cname), RvalueRef::bind(&mut __tmp_10))
        }
    });
    object!(m, std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_1());
    let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = { temporary!(__tmp_12: u64 = ZeroInitialization::zero_init());temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_11,   { temporary!(__tmp_12 =   ( (g ).size() ) as u64   ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::emplace_45_class_std_basic_string_view_char__ref_unsigned_long ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_11 , LvalueRef ::bind ( & mut name ) , RvalueRef ::bind ( & mut __tmp_12 ) , ) }   )   ).0 } ;
    {
        temporary!(__tmp_13: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_14: u32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool)  = ZeroInitialization::zero_init();
            {
                let __object = &raw mut m.__base;
                temporary!(
                    __tmp_13,
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        &raw mut __tmp_13,
                        c"x".as_ptr()
                    )
                );
                temporary!(__tmp_14 = 2_u32);
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::emplace_45_class_std_basic_string_view_char__unsigned_int ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_13 ) , RvalueRef ::bind ( & mut __tmp_14 ) , )
            };
        }
    };
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool)  = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_15 = 3);
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::emplace_45_const_class_std_basic_string_view_char__ref_int ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , LvalueRef ::bind ( & cname ) , RvalueRef ::bind ( & mut __tmp_15 ) , )
            };
        }
    };
    object!(u, std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____::constructor_1());
    {
        let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();
        std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::emplace_49_class_std_basic_string_view_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw mut u . __base ) , &raw mut __v , LvalueRef ::bind ( & mut name ) , LvalueRef ::bind ( & cname ) , ) ;
    };
    {
        let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_, bool)  = ZeroInitialization::zero_init();
        std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___std_basic_string_char____std___cpp2rust_key_of_map_std_basic_string_char___std_basic_string_char____std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char_____true_::emplace_49_const_char__ref_arr4arr_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw mut u . __base ) , &raw mut __v , & std::mem::transmute(*b"lit\0") , LvalueRef ::bind ( & mut name ) , ) ;
    };
    object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
        v,
        ()
    ));
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<LvalueRef<
            std_basic_string_view_char__std_char_traits_char__,
        >>::bind(&mut name),),
    );
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (<LvalueRef<
            Const<std_basic_string_view_char__std_char_traits_char__>,
        >>::bind(&cname),),
    );
    {
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%s %u %zu %s %s %s\n" .as_ptr() as *const libc::c_char ,   ((  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).0 ).as_ptr()   ,   (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1   ,   std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::size ( LvalueRef::bind(&raw const m . __base ) , )   ,   (  * ((  { temporary!(__tmp_16 = std::slice::from_raw_parts( c"abc" .as_ptr()  , (0..).take_while(|&i| *(c"abc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_unordered_map_std_basic_string_char___std_basic_string_char___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_basic_string_char____ :: operator_index_4 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_16 ) , ) }   ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   ,   ( *(v ).element( 1_usize  )  ).as_ptr()   ,   ( *temporary!(__tmp_17 =   {let mut __s =  ((p ).0 ).clone() ; __s.append_chars(((q ).0 ).chars()); __s}   )   ).as_ptr()   , )
    };
    0
}
pub unsafe fn allocator_allocate_43(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_44(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_45(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_46(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_47(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_f64);
        __p
    };
}
pub unsafe fn allocator_construct_48(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_destroy_49(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_50(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn pair_construct_22(
    __return: *mut (Vec<libc::c_char>, u32),
    first: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    second: RvalueRef<u64>,
) {
    let first = first.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *mut u64;
    {
        temporary!(__tmp_18: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_18 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_18),
                )
            };
            (&raw mut (*__return).1).write((*second) as u32);
        }
    };
    return;
}
pub unsafe fn pair_construct_23(
    __return: *mut (Vec<libc::c_char>, u32),
    first: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    second: RvalueRef<u32>,
) {
    let first = first.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *mut u32;
    {
        temporary!(__tmp_19: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_19 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_19),
                )
            };
            (&raw mut (*__return).1).write(*second);
        }
    };
    return;
}
pub unsafe fn pair_construct_24(
    __return: *mut (Vec<libc::c_char>, u32),
    first: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    second: RvalueRef<i32>,
) {
    let first = first.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *mut i32;
    {
        temporary!(__tmp_20: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_20 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_20),
                )
            };
            (&raw mut (*__return).1).write((*second) as u32);
        }
    };
    return;
}
pub unsafe fn pair_construct_35(
    __return: *mut (Vec<libc::c_char>, Vec<libc::c_char>),
    first: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    second: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) {
    let first = first.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    {
        temporary!(__tmp_21: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_21 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_21),
                )
            };
            {
                temporary!(__tmp_22 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).1,
                    LvalueRef::bind(second),
                    LvalueRef::bind(&mut __tmp_22),
                )
            };
        }
    };
    return;
}
pub unsafe fn pair_construct_36(
    __return: *mut (Vec<libc::c_char>, Vec<libc::c_char>),
    first: *const [libc::c_char; 4],
    second: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) {
    let second = second.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    {
        temporary!(__tmp_24: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            (&raw mut (*__return).0).write({
                let mut __tmp_23 = { (*first).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_23,
                    (0..).take_while(|&i| *(__tmp_23).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            {
                temporary!(__tmp_24 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).1,
                    LvalueRef::bind(second),
                    LvalueRef::bind(&mut __tmp_24),
                )
            };
        }
    };
    return;
}
pub unsafe fn pair_construct_41(
    __return: *mut (Vec<libc::c_char>, i32),
    first: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    second: RvalueRef<i32>,
) {
    let first = first.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *mut i32;
    {
        temporary!(__tmp_25: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_25 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_25),
                )
            };
            (&raw mut (*__return).1).write(*second);
        }
    };
    return;
}
pub unsafe fn pair_construct_42(
    __return: *mut (Vec<libc::c_char>, u32),
    first: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    second: RvalueRef<u64>,
) {
    let first = first.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *mut u64;
    {
        temporary!(__tmp_26: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_26 = CxxAllocator::zero_init());
                basic_string_construct_51(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_26),
                )
            };
            (&raw mut (*__return).1).write((*second) as u32);
        }
    };
    return;
}
pub unsafe fn basic_string_construct_51(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            )),
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            )),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn char_traits_eq_34(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<std_basic_string_view_char__std_char_traits_char__>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<std_basic_string_view_char__std_char_traits_char__>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
        let args = args.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            temporary!(__tmp_27: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            &({
                let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
                {
                    temporary!(__tmp_27 = CxxAllocator::zero_init());
                    basic_string_construct_51(
                        __p,
                        LvalueRef::bind(args),
                        LvalueRef::bind(&mut __tmp_27),
                    )
                };
                __p
            })
        };
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
        let args = args.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            temporary!(__tmp_28: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            &({
                let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
                {
                    temporary!(__tmp_28 = CxxAllocator::zero_init());
                    basic_string_construct_51(
                        __p,
                        LvalueRef::bind(args),
                        LvalueRef::bind(&mut __tmp_28),
                    )
                };
                __p
            })
        };
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, u32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, u32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Vec<libc::c_char>) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Vec<libc::c_char>) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___std_basic_string_char____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {}
