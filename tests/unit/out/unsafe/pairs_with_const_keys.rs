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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false__ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true__ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(K, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false__ { type DifferenceType = isize ; type ValueType = (K, Vec<libc::c_char>) ; type Pointer = *mut (K, Vec<libc::c_char>) ; type Reference = LvalueRef<(K, Vec<libc::c_char>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true__ { type DifferenceType = isize ; type ValueType = (K, Vec<libc::c_char>) ; type Pointer = *const (K, Vec<libc::c_char>) ; type Reference = LvalueRef<Const<(K, Vec<libc::c_char>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<K>,
        rest: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let first = first.as_ptr() as *mut K;
        let rest = rest.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
        K::constructor_3(&raw mut (*this).element, RvalueRef::bind(first));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___,
    pub element: K,
}
impl std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___  ;
        std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___::constructor_7(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        K::constructor_2(&raw mut (*this).element, LvalueRef::bind(&(*_a0).element));
    }
}
impl std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let first = first.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).element,
            RvalueRef::bind(first),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).element,
            RvalueRef::bind(&mut (*_a0).element),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_0(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<Const<K>> {
    let elements =  elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___  ;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__std_unique_ptr_int__std_default_delete_int___;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<K>,
        values_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let values_0 = values_0.as_ptr() as *mut K;
        let values_1 = values_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), RvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_const_K__std_unique_ptr_int___unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___,
}
impl std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___;
        std___cpp2rust_tuple_elements_0__const_K__std_unique_ptr_int__std_default_delete_int___::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
pub unsafe fn get_2(
    t: LvalueRef<std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<Const<K>> {
    let t = t.as_ptr() as *mut std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___;
    return LvalueRef::bind(
        (__cpp2rust_element_0(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *const K,
    );
}
pub unsafe fn get_3(
    t: LvalueRef<std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = t.as_ptr() as *mut std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut std_unique_ptr_int__std_default_delete_int__,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<K>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut K;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_2(__p, RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let args = args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let args = args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_4(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
    args: LvalueRef<Const<(K, Vec<libc::c_char>)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (K, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<K>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut K;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
    args: RvalueRef<(K, Vec<libc::c_char>)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (K, Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let args = args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____::constructor_1_2(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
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
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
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
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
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
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>,
    allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_16(
    __return: *mut CxxAllocator<(K, Vec<libc::c_char>)>,
    allocator: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    b: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let b = b.as_ptr() as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
    b: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let b = b.as_ptr() as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
    b: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    let b = b.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>,
    other: LvalueRef<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>>,
) {
    let allocator =
        allocator.as_ptr() as *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    let other =
        other.as_ptr() as *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
    other: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_23(
    allocator: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
    other: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    let other = other.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_K_ {
    __empty: EmptyObject,
}
impl std_equal_to_K_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<K>>,
        b: LvalueRef<Const<K>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_K_;
        let a = a.as_ptr() as *const K;
        let b = b.as_ptr() as *const K;
        return K::operator_eq(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_K_ {
    __empty: EmptyObject,
}
impl std_less_K_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<K>>,
        b: LvalueRef<Const<K>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_K_;
        let a = a.as_ptr() as *const K;
        let b = b.as_ptr() as *const K;
        return K::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn key(
        value: LvalueRef<Const<(K, std_unique_ptr_int__std_default_delete_int__)>>,
    ) -> LvalueRef<Const<K>> {
        let value = value.as_ptr() as *const (K, std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_K__std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_K__std_basic_string_char__ {
    pub unsafe fn key(value: LvalueRef<Const<(K, Vec<libc::c_char>)>>) -> LvalueRef<Const<K>> {
        let value = value.as_ptr() as *const (K, Vec<libc::c_char>);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , pub __allocator_ : *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___,
    pub __allocator_: *mut CxxAllocator<(K, Vec<libc::c_char>)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(K, Vec<libc::c_char>)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(K, Vec<libc::c_char>)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , pub __allocator_ : *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut node: *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  ; (&raw mut (*this).__node_).write(node ); (&raw mut (*this).__allocator_).write( Box::leak(Box::new(Default::default() )) as *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>   ); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; return ( ( * this ) . __node_ ).is_null() ;
} pub unsafe fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) > { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; return LvalueRef ::bind ( & mut ( * ( * this ) . __node_ ) . value ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} pub unsafe fn __release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = std::ptr::null_mut() ;
return node ;
} pub unsafe fn key_10_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<K > { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; return LvalueRef ::bind ( & mut ( * (&raw const (( * ( * this ) . __node_ ) . value ).0  as *mut K) ) ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char_____ { position : <std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char_____std_pair_const_K__std_basic_string_char____std_allocator_std_pair_const_K__std_basic_string_char____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { pub position : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : <std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        pair_construct_24(
            &raw mut (*this).value,
            RvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_1_3(
        this: *mut Self,
        args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__)>,
    ) {
        let args = args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_1_4(
        this: *mut Self,
        args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__)>,
    ) {
        let args = args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<K>,
    ) {
        let key = key.as_ptr() as *mut K;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            K::constructor_3(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key));
            std_unique_ptr_int__std_default_delete_int__::construct_1(
                &raw mut (*&raw mut (*this).value).1,
            );
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (K, std_unique_ptr_int__std_default_delete_int__),
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(K, Vec<libc::c_char>)>>) {
        let args = args.as_ptr() as *const (K, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(K, Vec<libc::c_char>)>) {
        let args = args.as_ptr() as *mut (K, Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (K, Vec<libc::c_char>),
}
impl std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___;
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            &raw mut (*this).value,
            ((&(*_a0).value).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___;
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (K, std_unique_ptr_int__std_default_delete_int__) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ ) ) . value as *mut (K, std_unique_ptr_int__std_default_delete_int__)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_26 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_26 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(K, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(K, Vec<libc::c_char>)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>
    {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_;
        (*this).__link_ = __cpp2rust_tree_next_26((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_26((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type DifferenceType = isize;
    type ValueType = (K, Vec<libc::c_char>);
    type Pointer = *mut (K, Vec<libc::c_char>);
    type Reference = LvalueRef<(K, Vec<libc::c_char>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = (K, Vec<libc::c_char>);
    type Pointer = *const (K, Vec<libc::c_char>);
    type Reference = LvalueRef<Const<(K, Vec<libc::c_char>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_32(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_33(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_34(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_K_,
    allocator_: CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>,
}
impl std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_K_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , value: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let value =  value.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const K   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<K >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const K  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__lower_bound_81_struct_K ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if   { let _a: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_34 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) }   } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__) ) ) ) , ) ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<K >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ ) ) . value ) , ) ).as_ptr() as *const K   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const K  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const K   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_27 ( parent , ) ;
} return if std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const K   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const K   ) , ) ) ;
;
;
__cpp2rust_tree_insert_31 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_2, std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____   , ) ;
link = left ;
} } pub unsafe fn insert_39_struct_std_pair_struct_K__class_std_unique_ptr_int____0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , value: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let value =  value.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn emplace_45_int_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , args_0: RvalueRef<i32 >, args_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_int_class_std_unique_ptr_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_struct_K ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<K >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut K  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_int_class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args =  args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args =  args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_K ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const K  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const K   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_K_,
    allocator_: CxxAllocator<(K, Vec<libc::c_char>)>,
}
impl std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(K, Vec<libc::c_char>)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(K, Vec<libc::c_char>)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_K_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (K, Vec<libc::c_char>)  = (  * values   ).begin() ; let _last: *const (K, Vec<libc::c_char>)  = (  * values   ).end() ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::insert_43_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_, bool) , value: LvalueRef<Const<(K, Vec<libc::c_char>) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let value =  value.as_ptr() as *const (K, Vec<libc::c_char>)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const K   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ , value: LvalueRef<Const<(K, Vec<libc::c_char>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let value =  value.as_ptr() as *const (K, Vec<libc::c_char>)  ; { return { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_3, std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_3 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<K >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const K  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__lower_bound_81_struct_K ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; if   { let _a: *const CxxAllocator<(K, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(K, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) }   } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___  = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__new_77_struct_std_pair_const_struct_K__class_std_basic_string_char___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (K, Vec<libc::c_char>) ) ) ) , ) ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<K >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ ) ) . value ) , ) ).as_ptr() as *const K   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const K  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const K   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_27 ( parent , ) ;
} return if std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const K   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const K   ) , ) ) ;
;
;
__cpp2rust_tree_insert_31 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ , ) -> std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_6, std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base) as *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__new_77_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___, __base) as *const std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ptr_0 ( this: LvalueRef<Self> , mut first : *const (K, Vec<libc::c_char>) , mut last : *const (K, Vec<libc::c_char>) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_7 = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_struct_K__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(K, Vec<libc::c_char>) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *const (K, Vec<libc::c_char>)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_K__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(K, Vec<libc::c_char>) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_K__std_basic_string_char___ { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let args =  args.as_ptr() as *mut (K, Vec<libc::c_char>)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_struct_K ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let key =  key.as_ptr() as *const K  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const K   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(K, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(K, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(K, Vec<libc::c_char>)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(K, Vec<libc::c_char>)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(K, Vec<libc::c_char>)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(K, Vec<libc::c_char>)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_K__std_unique_ptr_int___value_compare {
    compare_: std_less_K_,
}
impl std_map_K__std_unique_ptr_int___value_compare {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub __base : std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ , }
impl std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<K >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *mut std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut K  ; return LvalueRef ::bind ( { temporary!(__tmp_8: (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_8, std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_8 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<K >, ) { let this =  this.as_ptr() as *mut std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut K  ; std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_struct_K ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_struct_K ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<K >, ) { let this =  this.as_ptr() as *mut std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut K  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_9: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  =   { temporary!(__tmp_9 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_struct_K ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_9 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_K__std_basic_string_char___value_compare {
    compare_: std_less_K_,
}
impl std_map_K__std_basic_string_char___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ { pub __base : std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_ , }
impl std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____  ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____  ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(K, Vec<libc::c_char>)> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(K, Vec<libc::c_char>)>  ; std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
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
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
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
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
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
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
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
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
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
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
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
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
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
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {}
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__)>,
    ) {
        let args = args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<K>,
    ) {
        let key = key.as_ptr() as *mut K;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            K::constructor_3(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key));
            std_unique_ptr_int__std_default_delete_int__::construct_1(
                &raw mut (*&raw mut (*this).value).1,
            );
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (K, std_unique_ptr_int__std_default_delete_int__),
}
impl std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_35(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_36))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_37))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_37))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) > { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ; let mut old : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ =   * this   ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(K, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (K, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (K, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(K, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: H,
    equal_: std_equal_to_K_,
    allocator_: CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>,
}
impl std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<H >>, equal: LvalueRef<Const<std_equal_to_K_ >>, allocator: LvalueRef<Const<CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> >>, ) { let hash =  hash.as_ptr() as *const H  ; let equal =  equal.as_ptr() as *const std_equal_to_K_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn extract_55 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ , key: LvalueRef<Const<K >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const K  ; let mut position : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::find_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_10: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_10 = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_24 ( LvalueRef::bind(this ) , ) ); operator_eq_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_2(__return, std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) , LvalueRef::bind(& ( * this ) . allocator_ )) ;
return ;
;
} pub unsafe fn insert_56 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let node =  node.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; { if std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::empty ( LvalueRef::bind(&raw const ( * node ) ) , ) { __return .write ( std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_24 ( LvalueRef::bind(this ) , ) , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} let mut code : usize = H :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind (  (std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind(&raw const ( * node ) ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)   ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
{ let mut found : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind (  (std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind(&raw const ( * node ) ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)   ) , ) ).as_ptr() as *const K   ) , code , ) ;
;
;
if ! ( found ).is_null() { { std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut (*__return).position,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
(&raw mut (*__return).inserted).write(false ) ;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_3(&raw mut (*__return).node, RvalueRef::bind(node )) ;
} ;
return ;
;
} } __return .write ( std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ { position : std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this ) , std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::__release ( LvalueRef::bind(&raw mut ( * node ) ) , ) , code , std::ptr::null_mut() , ) , inserted : true , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<K >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const K  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v,  base_ptr!(  { let __object = ( this ) .cast_const() ; let _key: *const K  = key ; let _code: usize  = H :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let mut bucket : usize = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link =   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ;
;
;
'loop_: while   ( ( * previous ) . next ) != ( link )   { previous = ( * previous ) . next ;
} let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( next ) .cast_const() , ) } else { bucket } ;
;
;
if   ( next_bucket ) != ( bucket )   { ( * ( * this ) . buckets_ . offset ( ( next_bucket ) as isize ) ) = previous ;
} if (   ( previous ) == (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   )   ) && (   ( ( next ).is_null() ) || (   ( next_bucket ) != ( bucket )   )   ) { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = std::ptr::null_mut() ;
} ( * previous ) . next = next ;
( * link ) . next = std::ptr::null_mut() ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if   { let _a: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_11: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_11 = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__) ) ) ) , ) ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<K >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *const std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ ) ) . value ) , ) ).as_ptr() as *const K   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *const std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let mut count : usize = __cpp2rust_next_bucket_count_35 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let mut code : usize = H :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const K   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_struct_K ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<K >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut K  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let args =  args.as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_struct_K ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<K >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const K  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_K_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const K   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_36: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_37: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub __base : std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ , }
impl std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_12: H = ZeroInitialization::zero_init());temporary!(__tmp_13: std_equal_to_K_ = ZeroInitialization::zero_init());temporary!(__tmp_14: CxxAllocator<(K, std_unique_ptr_int__std_default_delete_int__)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_12 = <H >::default() ) ), LvalueRef::bind(temporary!(__tmp_13 = <std_equal_to_K_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_14 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<K >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *mut std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut K  ; let mut code : usize = H :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int____ = std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__find_91_struct_K ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_15: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_15 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_struct_K ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_15 ) , RvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  ; std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct K {
    pub k: i32,
}
impl K {
    pub unsafe fn constructor_1(this: *mut Self, mut k: i32) {
        (&raw mut (*this).k).write(k);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<K>>) {
        let o = o.as_ptr() as *const K;
        (&raw mut (*this).k).write((*o).k);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_40)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<K>) {
        let o = o.as_ptr() as *mut K;
        (&raw mut (*this).k).write((*o).k);
        (*o).k = -1_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)).prefix_inc();
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<K>>) -> bool {
        let this = this.as_ptr() as *const K;
        let o = o.as_ptr() as *const K;
        return ((*this).k) == ((*o).k);
    }
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<K>>) -> bool {
        let this = this.as_ptr() as *const K;
        let o = o.as_ptr() as *const K;
        return ((*this).k) < ((*o).k);
    }
}
impl CopyAssignable for K {
    unsafe fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<K>>) -> LvalueRef<K> {
        let this = this.as_ptr() as *mut K;
        let o = o.as_ptr() as *const K;
        (*this).k = (*o).k;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_40)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for K {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<K>) -> LvalueRef<K> {
        let this = this.as_ptr() as *mut K;
        let o = o.as_ptr() as *mut K;
        (*this).k = (*o).k;
        (*o).k = -2_i32;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)).prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
pub static mut copies_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut moves_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct H {
    __empty: EmptyObject,
}
impl H {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, k: LvalueRef<Const<K>>) -> usize {
        let this = this.as_ptr() as *const H;
        let k = k.as_ptr() as *const K;
        return (*k).k as usize;
    }
}
pub unsafe fn report_42(mut what: *const libc::c_char) {
    libc::printf(
        c"%s: %d copies %d moves\n".as_ptr() as *const libc::c_char,
        what,
        *std::cell::LazyCell::force_mut(&mut *&raw mut copies_40),
        *std::cell::LazyCell::force_mut(&mut *&raw mut moves_41),
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_40)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, (K, std_unique_ptr_int__std_default_delete_int__), |a| {
        temporary!(__tmp_16: K = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_16, K::constructor_1(&raw mut __tmp_16, 1));
            temporary!(
                __tmp_17,
                std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                    &raw mut __tmp_17,
                    Box::leak(Box::new(4)) as *mut i32
                )
            );
            pair_construct_43(
                a,
                RvalueRef::bind(&mut __tmp_16),
                RvalueRef::bind(&mut __tmp_17),
            )
        }
    });
    report_42(c"make".as_ptr());
    object!(b, (K, std_unique_ptr_int__std_default_delete_int__), |b| {
        move_keyed_pair(b, (&mut a).bind_rvalue())
    });
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (a).0.k,
        (b).0.k,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (b).1,
        )))
        .as_ptr() as *mut i32),
    );
    report_42(c"move".as_ptr());
    object!(m, std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_18: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: K = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_18,
                std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                    &raw mut __tmp_18,
                    Box::leak(Box::new(5)) as *mut i32
                )
            );
            assign!(( * ((  { let __object = &raw mut m ; temporary!(__tmp_19, K::constructor_1(&raw mut __tmp_19, 3 ) ); std_map_K__std_unique_ptr_int__std_default_delete_int____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) )  = RvalueRef(__tmp_18))
        }
    };
    report_42(c"index".as_ptr());
    {
        temporary!(__tmp_20: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
            {
                let __object = &raw mut m.__base;
                temporary!(__tmp_20 = 4);
                temporary!(
                    __tmp_21,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        &raw mut __tmp_21,
                        Box::leak(Box::new(6)) as *mut i32
                    )
                );
                std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::emplace_45_int_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_20 ) , RvalueRef ::bind ( & mut __tmp_21 ) , )
            };
        }
    };
    {
        let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
        std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::insert_38 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut b ) , ) ;
    };
    {
        temporary!(__tmp_23: K = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: (K, std_unique_ptr_int__std_default_delete_int__) = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
            {
                let __object = &raw mut m.__base;
                temporary!(__tmp_22, {
                    temporary!(__tmp_23, K::constructor_1(&raw mut __tmp_23, 9));
                    temporary!(
                        __tmp_24,
                        std_unique_ptr_int__std_default_delete_int__::construct_1(
                            &raw mut __tmp_24
                        )
                    );
                    make_pair_44(
                        &raw mut __tmp_22,
                        RvalueRef::bind(&mut __tmp_23),
                        RvalueRef::bind(&mut __tmp_24),
                    )
                });
                std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::insert_39_struct_std_pair_struct_K__class_std_unique_ptr_int____0 ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_22 ) , )
            };
        }
    };
    report_42(c"insert".as_ptr());
    object!(c, (K, std_unique_ptr_int__std_default_delete_int__), |c| {
        temporary!(__tmp_25: std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());
        move_keyed_pair( c , ( (std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_25 = std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) ) ) ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__)   ).bind_rvalue())
    });
    libc:: printf ( c"%d %d %zu\n" .as_ptr() as *const libc::c_char ,   (c ).0 . k   ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const (c ).1 ) , ) ).as_ptr() as *mut i32 )     ,   std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::size ( LvalueRef::bind(&raw const m . __base ) , )   , ) ;
    report_42(c"convert".as_ptr());
    object!(names,  std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____  , |names| { temporary!(__tmp_28: K = ZeroInitialization::zero_init());temporary!(__tmp_29: K = ZeroInitialization::zero_init());temporary!(__tmp_27: [ (K, Vec<libc::c_char>) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_26: CxxInitializerList<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());std_map_K__std_basic_string_char___std_less_K___std_allocator_std_pair_const_K__std_basic_string_char____::constructor_11(names, ParameterObject::bind(temporary!(__tmp_26 = CxxInitializerList::new(  temporary!(__tmp_27, {   { temporary!(__tmp_28, K::constructor_1(&raw mut __tmp_28, 1 ) ); pair_construct_45 ( &raw mut (*&raw mut __tmp_27)[0] , RvalueRef ::bind ( & mut __tmp_28 ) , & std::mem::transmute(*b"one\0") , ) }   ;
  { temporary!(__tmp_29, K::constructor_1(&raw mut __tmp_29, 2 ) ); pair_construct_45 ( &raw mut (*&raw mut __tmp_27)[1] , RvalueRef ::bind ( & mut __tmp_29 ) , & std::mem::transmute(*b"two\0") , ) }   ;
} )  as *const (K, Vec<libc::c_char>)   , 2) )) )  });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_40)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)
    };
    object!(d, (K, Vec<libc::c_char>), |d| {
        temporary!(__tmp_30: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = ZeroInitialization::zero_init());
        Constructor::construct( d , (( (std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut names . __base ) , ) ) ) ) ) , ) ).as_ptr() as *mut (K, Vec<libc::c_char>)   ).bind_lvalue_const(),))
    });
    object!(e, (K, Vec<libc::c_char>), |e| Constructor::construct(
        e,
        ((&mut d).bind_lvalue_const(),)
    ));
    object!(f, (K, Vec<libc::c_char>), |f| Constructor::construct(
        f,
        ((&mut d).bind_rvalue(),)
    ));
    object!(g, (K, Vec<libc::c_char>), |g| Constructor::construct(
        g,
        ((&mut f).bind_lvalue_const(),)
    ));
    object!(h, (K, Vec<libc::c_char>), |h| Constructor::construct(
        h,
        ((&g).bind_lvalue_const(),)
    ));
    libc::printf(
        c"%d %s %d %s %d\n".as_ptr() as *const libc::c_char,
        (d).0.k,
        ((e).1).as_ptr(),
        (f).0.k,
        ((h).1).as_ptr(),
        (g).0.k,
    );
    report_42(c"names".as_ptr());
    object!(v, CxxVector<(K, Vec<libc::c_char>)>, |v| {
        temporary!(__tmp_31: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ = ZeroInitialization::zero_init());
        {
            Constructor::construct(v, ());
            let mut __pos = (*(v)).end();
            CxxVector::<(K, Vec<libc::c_char>) , CxxAllocator<(K, Vec<libc::c_char>)> >::insert_iterators( (v).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_31 = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::begin_18 ( LvalueRef::bind(&raw mut names . __base ) , ) )).bind_parameter_object(), (temporary!(__tmp_32 = std___cpp2rust_tree_K__std_pair_const_K__std_basic_string_char____std___cpp2rust_key_of_map_K__std_basic_string_char____std_less_K___std_allocator_std_pair_const_K__std_basic_string_char_____true_::end_21 ( LvalueRef::bind(&raw mut names . __base ) , ) )).bind_parameter_object(), );
        }
    });
    {
        temporary!(__tmp_33: RandomAccessIterator<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_33 = (v).begin());
            temporary!(__tmp_34 = (v).end());
            sort_46(
                ParameterObject::bind(&mut __tmp_33),
                ParameterObject::bind(&mut __tmp_34),
                lambda!(Generic, {}, |x: LvalueRef<
                    Const<(K, Vec<libc::c_char>)>,
                >,
                                      y: LvalueRef<
                    Const<(K, Vec<libc::c_char>)>,
                >|
                 -> bool {
                    let x = x.as_ptr() as *const (K, Vec<libc::c_char>);
                    let y = y.as_ptr() as *const (K, Vec<libc::c_char>);
                    return {
                        let _o: *const K = &(*x).0;
                        K::operator_lt(LvalueRef::bind(&raw const (*y).0), LvalueRef::bind(_o))
                    };
                }),
            )
        }
    };
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)).0.k,
        ((*(v).element(0_usize)).1).as_ptr(),
    );
    object!(
        t,
        std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___,
        |t| {
            temporary!(__tmp_35: K = ZeroInitialization::zero_init());
            temporary!(__tmp_36: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___::constructor_3_1(
                t,
                RvalueRef::bind(temporary!(__tmp_35, K::constructor_1(&raw mut __tmp_35, 5))),
                RvalueRef::bind(temporary!(
                    __tmp_36,
                    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                        &raw mut __tmp_36,
                        Box::leak(Box::new(7)) as *mut i32
                    )
                )),
            )
        }
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_40)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut moves_41)
    };
    object!(
        u,
        std_tuple_const_K__std_unique_ptr_int__std_default_delete_int___::constructor_5(
            RvalueRef::bind(&mut t)
        )
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (*((get_2(LvalueRef::bind(&mut u))).as_ptr() as *const K)).k,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*((get_3(LvalueRef::bind(&mut u))).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__)),
        )))
        .as_ptr() as *mut i32),
        (*((get_2(LvalueRef::bind(&mut t))).as_ptr() as *const K)).k,
    );
    report_42(c"tuple".as_ptr());
    object!(n, std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_37: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: K = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_37,
                std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
                    &raw mut __tmp_37,
                    Box::leak(Box::new(1)) as *mut i32
                )
            );
            assign!(( * ((  { let __object = &raw mut n ; temporary!(__tmp_38, K::constructor_1(&raw mut __tmp_38, 1 ) ); std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_38 ) , ) }   ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) )  = RvalueRef(__tmp_37))
        }
    };
    object!(node,  std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____  , |node| { temporary!(__tmp_39: K = ZeroInitialization::zero_init());  { let __object = &raw mut n . __base ; temporary!(__tmp_39, K::constructor_1(&raw mut __tmp_39, 1 ) ); std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::extract_55 ( LvalueRef::bind(__object) , node , LvalueRef ::bind ( & mut __tmp_39 ) , ) }    });
    ( * ((std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____::key_10_struct_std_pair_const_struct_K__class_std_unique_ptr_int___ ( LvalueRef::bind(&raw const node ) , ) ).as_ptr() as *mut K ) ) . k = 2 ;
    {
        temporary!(__tmp_40: std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_40, std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::insert_56 ( LvalueRef::bind(&raw mut n . __base ) , &raw mut __tmp_40 , RvalueRef ::bind ( & mut node ) , ) );
        }
    };
    {
        temporary!(__tmp_41: K = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((  { let __object = &raw mut n ; temporary!(__tmp_41, K::constructor_1(&raw mut __tmp_41, 2 ) ); std_unordered_map_K__std_unique_ptr_int__std_default_delete_int____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____ :: operator_index_4 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_41 ) , ) }   ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 )     , )
    };
    0
}
pub unsafe fn make_pair_44(
    __return: *mut (K, std_unique_ptr_int__std_default_delete_int__),
    x: RvalueRef<K>,
    y: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let x = x.as_ptr() as *mut K;
    let y = y.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        pair_construct_47(__return, RvalueRef::bind(x), RvalueRef::bind(y));
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn sort_46(
    first: ParameterObject<RandomAccessIterator<(K, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(K, Vec<libc::c_char>)>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(K, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(K, Vec<libc::c_char>)>;
    {
        temporary!(__tmp_42: RandomAccessIterator<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_42,
                Constructor::construct(&raw mut __tmp_42, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_43,
                Constructor::construct(&raw mut __tmp_43, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_48(
                ParameterObject::bind(&mut __tmp_42),
                ParameterObject::bind(&mut __tmp_43),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn stable_sort_generic_48(
    first: ParameterObject<RandomAccessIterator<(K, Vec<libc::c_char>)>>,
    last: ParameterObject<RandomAccessIterator<(K, Vec<libc::c_char>)>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(K, Vec<libc::c_char>)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(K, Vec<libc::c_char>)>;
    {
        temporary!(__tmp_44: RandomAccessIterator<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<(K, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_44,
                Constructor::construct(&raw mut __tmp_44, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_45,
                Constructor::construct(&raw mut __tmp_45, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<(K, Vec<libc::c_char>)>>,
                 b: LvalueRef<Const<(K, Vec<libc::c_char>)>>|
                 -> bool {
                    let a = a.as_ptr() as *const (K, Vec<libc::c_char>);
                    let b = b.as_ptr() as *const (K, Vec<libc::c_char>);
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<(K, Vec<libc::c_char>)>>,
                            LvalueRef<Const<(K, Vec<libc::c_char>)>>,
                        ) -> bool>(0)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn allocator_allocate_49(
    self_: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (K, Vec<libc::c_char>) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    return <CxxAllocator<(K, Vec<libc::c_char>)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_50(
    _a0: LvalueRef<Const<CxxAllocator<(K, Vec<libc::c_char>)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(K, Vec<libc::c_char>)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(K, Vec<libc::c_char>)>() as u64) as usize;
}
pub unsafe fn allocator_construct_51(
    _a0: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
    mut object: *mut (K, Vec<libc::c_char>),
    args: LvalueRef<(K, Vec<libc::c_char>)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (K, Vec<libc::c_char>);
    {
        let __p: *mut (K, Vec<libc::c_char>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_52(
    _a0: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
    mut object: *mut (K, Vec<libc::c_char>),
    args: RvalueRef<(K, Vec<libc::c_char>)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (K, Vec<libc::c_char>);
    {
        let __p: *mut (K, Vec<libc::c_char>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_53(
    _a0: LvalueRef<CxxAllocator<(K, Vec<libc::c_char>)>>,
    mut object: *mut (K, Vec<libc::c_char>),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(K, Vec<libc::c_char>)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn pair_construct_24(
    __return: *mut (K, std_unique_ptr_int__std_default_delete_int__),
    first: RvalueRef<i32>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_ptr() as *mut i32;
    let second = second.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        K::constructor_1(&raw mut (*__return).0, *first);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).1,
            RvalueRef::bind(second),
        );
    };
    return;
}
pub unsafe fn pair_construct_43(
    __return: *mut (K, std_unique_ptr_int__std_default_delete_int__),
    first: RvalueRef<K>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_ptr() as *mut K;
    let second = second.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        K::constructor_3(&raw mut (*__return).0, RvalueRef::bind(first));
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).1,
            RvalueRef::bind(second),
        );
    };
    return;
}
pub unsafe fn pair_construct_45(
    __return: *mut (K, Vec<libc::c_char>),
    first: RvalueRef<K>,
    second: *const [libc::c_char; 4],
) {
    let first = first.as_ptr() as *mut K;
    {
        K::constructor_3(&raw mut (*__return).0, RvalueRef::bind(first));
        (&raw mut (*__return).1).write({
            let mut __tmp_46 = { (*second).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_46,
                (0..).take_while(|&i| *(__tmp_46).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    };
    return;
}
pub unsafe fn pair_construct_47(
    __return: *mut (K, std_unique_ptr_int__std_default_delete_int__),
    first: RvalueRef<K>,
    second: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let first = first.as_ptr() as *mut K;
    let second = second.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        K::constructor_3(&raw mut (*__return).0, RvalueRef::bind(first));
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).1,
            RvalueRef::bind(second),
        );
    };
    return;
}
impl Constructor<(RvalueRef<Self>,)> for K {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        K::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for K {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        K::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type IndirectionResult = LvalueRef<(K, Vec<libc::c_char>)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(K, Vec<libc::c_char>)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (K, Vec<libc::c_char>))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(K, std_unique_ptr_int__std_default_delete_int__) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (K, std_unique_ptr_int__std_default_delete_int__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for H {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_K_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_32(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_K__std_basic_string_char____false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_33(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl CopyAssignable for std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_hash_table_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____H__std_equal_to_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::copy_assign is never defined") } }
impl CopyAssignable for std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_K__std_pair_const_K__std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_K__std_unique_ptr_int__std_default_delete_int_____std_less_K___std_allocator_std_pair_const_K__std_unique_ptr_int__std_default_delete_int______true_::copy_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copies_40);
    std::cell::LazyCell::force(&*&raw const moves_41);
}
