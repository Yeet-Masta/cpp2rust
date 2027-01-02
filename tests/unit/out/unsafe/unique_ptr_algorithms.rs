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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
pub static mut in_place_0: std::cell::LazyCell<std_in_place_t> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { container_ : *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ , }
impl std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let container =  container.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; (&raw mut (*this).container_).write(  container   ); } pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> LvalueRef<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::push_back_45 ( LvalueRef::bind(&raw mut ( * ( * this ) . container_ ) ) , RvalueRef ::bind ( value ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub unsafe fn back_inserter_1 ( container: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) -> std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____{
    let container =  container.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ;
    return {
        let mut __v: std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false__
{
    base_: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = *mut std_unique_ptr_int__std_default_delete_int__ ; type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true__
{
    base_: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = *const std_unique_ptr_int__std_default_delete_int__ ; type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__
{
    base_: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = *mut std_unique_ptr_int__std_default_delete_int__ ; type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__
{
    base_: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true__ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = *const std_unique_ptr_int__std_default_delete_int__ ; type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______
{
    base_: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_rvalue(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> , ) { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; return RvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . base_ ).bind_lvalue_const())).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) ;
} pub unsafe fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> ; type Reference = RvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        ! (   Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())   )
    };
}pub unsafe fn make_move_iterator_3 ( it : ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______{
    let it = it.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    {
        temporary!(__tmp_2: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  = ZeroInitialization::zero_init();
            std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_2, Constructor::construct( &raw mut __tmp_2 , ((it ).bind_rvalue(),)) )) ) ;
            __v
        };
    };
}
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
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std_unique_ptr_int__std_default_delete_int__ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std_unique_ptr_int__std_default_delete_int__ = Box::leak(Box::new(
                <std_unique_ptr_int__std_default_delete_int__>::zero_init(),
            ));
            std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___  = Box::leak(Box::new(<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ >::zero_init()));
            std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> >>, args_1 : *const [ libc::c_char ; 2] , args_2: RvalueRef<*mut ::libc::c_void >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let args_2 = args_2.as_ptr() as *mut *mut ::libc::c_void;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_1_2(__p, args_1 , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, args_3: RvalueRef<*mut i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let args_3 = args_3.as_ptr() as *mut *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_2_3(__p,   * args_1   , RvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, args_3: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let args_3 = args_3.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_2_4(__p,   * args_1   , RvalueRef::bind(args_2 ), RvalueRef::bind(args_3 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> >>, args: RvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____{
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let args = args.as_ptr()
        as *mut (
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        );
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____::constructor_1_5(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) -> *mut std_unique_ptr_int__std_default_delete_int__ {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        return __cpp2rust_new_node_4(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: *mut std_unique_ptr_int__std_default_delete_int__,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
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
    allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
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
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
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
    __return: *mut CxxAllocator<(
        Vec<libc::c_char>,
        std_unique_ptr_int__std_default_delete_int__,
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    >,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let b = b.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_17(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let b = b.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_18(
    allocator: LvalueRef<
        CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>,
    >,
) {
    let allocator = allocator.as_ptr()
        as *mut CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    let other = other.as_ptr()
        as *mut CxxAllocator<(
            Vec<libc::c_char>,
            std_unique_ptr_int__std_default_delete_int__,
        )>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_basic_string_char__;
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___
{
    __empty: EmptyObject,
}
impl
    std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___
{
    pub unsafe fn key(
        value: LvalueRef<
            Const<(
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            )>,
        >,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr()
            as *const (
                Vec<libc::c_char>,
                std_unique_ptr_int__std_default_delete_int__,
            );
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ , allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  ; (&raw mut (*this).__node_).write(node ); (&raw mut (*this).__allocator_).write( Box::leak(Box::new(Default::default() )) as *mut CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>   ); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; return ( ( * this ) . __node_ ).is_null() ;
} pub unsafe fn value ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) > { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; return LvalueRef ::bind ( & mut ( * ( * this ) . __node_ ) . value ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} pub unsafe fn __release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = std::ptr::null_mut() ;
return node ;
} pub unsafe fn key_10_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; return LvalueRef ::bind ( & mut ( * (&raw const (( * ( * this ) . __node_ ) . value ).0  as *mut Vec<libc::c_char>) ) ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub __slots_: *mut *mut std_unique_ptr_int__std_default_delete_int__,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut std_unique_ptr_int__std_default_delete_int__,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =  this.as_ptr() as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *mut std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub __slots_: *mut *mut std_unique_ptr_int__std_default_delete_int__,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut std_unique_ptr_int__std_default_delete_int__,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
        let this =  this.as_ptr() as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *const std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_sub_19(
    a: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
) -> isize {
    let a =  a.as_ptr() as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
    return (((*a).__position_).wrapping_sub((*b).__position_)) as isize;
}
pub unsafe fn operator_ne_20(
    a: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_21(
    a: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
    return ((*a).__position_) != ((*b).__position_);
}
impl std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_5_1(this: *mut Self, mut first: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , mut last: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  ; (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__append_70_class_std_move_iterator_class___gnu_cxx___normal_iterator_class_std_unique_ptr_int__ptr__class_std_vector_class_std_unique_ptr_int_______ ( LvalueRef::bind(this ) , first .clone() , last .clone() , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____
{
    slots_: *mut *mut std_unique_ptr_int__std_default_delete_int__,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *const std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return   { let _index: usize  = ( * this ) . size_ ; std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , _index , ) }   ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *const std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return   { let _index: usize  = ( * this ) . size_ ; std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__const_iterator ( LvalueRef::bind(this ) , _index , ) }   ;
} pub unsafe fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ;   { let __object = this ; let _value: *mut std_unique_ptr_int__std_default_delete_int__  = std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__new_63_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ; std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link_back ( LvalueRef::bind(__object) , _value , ) }   ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ;   { let _value: *mut std_unique_ptr_int__std_default_delete_int__  =   * ( * this ) . slots_ . offset ( (   ( ( * this ) . first_ ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize )   ; std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__delete ( LvalueRef::bind(this ) , _value , ) }   ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; 'loop_: while   ( ( * this ) . size_ ) > ( 0_usize )   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut std_unique_ptr_int__std_default_delete_int__ , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this =  this.as_ptr() as *const std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return { let mut __v: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *const std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return { let mut __v: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if   ( ( * this ) . size_ ) < ( ( * this ) . capacity_ )   { ;
return ;
;
} let mut capacity : usize = if   ( ( * this ) . capacity_ ) == ( 0_usize )   { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut std_unique_ptr_int__std_default_delete_int__ = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std_unique_ptr_int__std_default_delete_int__ ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( ( * this ) . size_ )   { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) =   * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( i )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize )   ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std_unique_ptr_int__std_default_delete_int__ >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut std_unique_ptr_int__std_default_delete_int__ , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} unsafe fn __new_63_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std_unique_ptr_int__std_default_delete_int__ { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let args =  args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; return __cpp2rust_new_element_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __append_70_class_std_move_iterator_class___gnu_cxx___normal_iterator_class_std_unique_ptr_int__ptr__class_std_vector_class_std_unique_ptr_int_______ ( this: LvalueRef<Self> , mut first : std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , mut last : std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; 'loop_: while   { let _a: *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  = & first ; operator_ne_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ;
std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ :: operator_inc_9 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std_unique_ptr_int__std_default_delete_int__ >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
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
impl std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).value,
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std___cpp2rust_list_link,
    pub value: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___;
        (&raw mut (*this).__base).write((*_a0).__base);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this =  this.as_ptr() as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___,
                __base
            )
                as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *mut std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<std_unique_ptr_int__std_default_delete_int__>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_,
            >,
        >,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>> {
        let this =  this.as_ptr() as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___,
                __base
            )
                as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *const std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_22(
    a: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_23(
    a: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    let b = b.as_ptr()
        as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_24(
    a: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____
{
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).end_).write( Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>  ; (&raw mut (*this).end_).write( Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *const std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ { let this =  this.as_ptr() as *const std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return   ( ( * this ) . size_ ) == ( 0_usize )   ;
} pub unsafe fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . next , std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base) as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ ) ) . value ) ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ;   { let __object = this ; let _next: *mut std___cpp2rust_list_link  = ( * this ) . end_ ; let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__new_75_class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) , __base) as *mut std___cpp2rust_list_link   ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(__object) , _next , _link , ) }   ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let mut link : *mut std___cpp2rust_list_link = ( * ( * this ) . end_ ) . next ;
;
;
'loop_: while   ( link ) != ( ( * this ) . end_ )   { let mut next : *mut std___cpp2rust_list_link = ( * link ) . next ;
;
;
std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__delete ( LvalueRef::bind(this ) ,  derived_ptr!(link , std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base) as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___   , ) ;
link = next ;
} std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn splice_58 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let other =  other.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if   ( this ) != (   other   )   { { temporary!(__tmp_3: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());temporary!(__tmp_4: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _other: *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  = other ; let _first: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; let _last: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_4 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_62 ( LvalueRef::bind(__object) , position , LvalueRef ::bind ( _other ) , _first , _last , ) }   } ;
} } pub unsafe fn splice_60 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, mut element : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let other =  other.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if (   ( position . __link_ ) != ( element . __link_ )   ) && (   ( position . __link_ ) != ( ( * element . __link_ ) . next )   ) {   { let __object = this ; let _next: *mut std___cpp2rust_list_link  = position . __link_ ; let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__unlink ( LvalueRef::bind(&raw mut ( * other ) ) , element . __link_ , ) , __base) as *mut std___cpp2rust_list_link   ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(__object) , _next , _link , ) }   ;
} } pub unsafe fn splice_62 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, mut first : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , mut last : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let other =  other.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if   { let _a: *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = & position ; operator_eq_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { ;
return ;
;
} 'loop_: while   { let _a: *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = & first ; operator_ne_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { let mut link : *mut std___cpp2rust_list_link = first . __link_ ;
;
;
std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__link ( LvalueRef::bind(this ) , position . __link_ ,  base_ptr!(std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::__unlink ( LvalueRef::bind(&raw mut ( * other ) ) , link , ) , __base) as *mut std___cpp2rust_list_link   , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; ( * ( * this ) . end_ ) . next = ( * this ) . end_ ;
( * ( * this ) . end_ ) . previous = ( * this ) . end_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __link ( this: LvalueRef<Self> , mut next : *mut std___cpp2rust_list_link , mut link : *mut std___cpp2rust_list_link , ) -> std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; ( * link ) . next = next ;
( * link ) . previous = ( * next ) . previous ;
( * ( * next ) . previous ) . next = link ;
( * next ) . previous = link ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} unsafe fn __unlink ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_list_link , ) -> *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; ( * ( * link ) . previous ) . next = ( * link ) . next ;
( * ( * link ) . next ) . previous = ( * link ) . previous ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base) as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___   ;
} pub unsafe fn merge_70_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( this: LvalueRef<Self> , other: LvalueRef<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >, mut compare : FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let other =  other.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if   ( this ) == (   other   )   { ;
return ;
;
} let mut position : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(this ) , ) ;
;
;
'loop_: while { temporary!(__tmp_5: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());(   { let _a: *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_  = & position ; temporary!(__tmp_5 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(this ) , ) ); operator_ne_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) }   ) && ( ! ( std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::empty ( LvalueRef::bind(&raw const ( * other ) ) , ) ) ) } { if compare .call ( LvalueRef ::bind (  (std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::front_36 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__   ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) { { temporary!(__tmp_6: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _other: *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  = other ; let _element: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_6 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_60 ( LvalueRef::bind(__object) , { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& position )) ;
__v } , LvalueRef ::bind ( _other ) , _element , ) }   } ;
} else { std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } { temporary!(__tmp_7: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _position: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_7 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_58 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( other ) , ) }   } ;
} pub unsafe fn sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( this: LvalueRef<Self> , mut compare : FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; if   ( ( * this ) . size_ ) < ( 2_usize )   { ;
return ;
;
} object!(half, std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_2(LvalueRef::bind(& ( * this ) . allocator_ ))); ;
;
let mut middle : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(this ) , ) ;
;
;
{ let mut i : usize = ( ( * this ) . size_ ) . wrapping_div ( 2_usize ) ;
;
;
'loop_: while   ( i ) > ( 0_usize )   { 'for_body: { std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut middle ) , ) ;
} i .prefix_dec() ;
} } { temporary!(__tmp_8: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());temporary!(__tmp_9: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());  { let __object = &raw mut half ; let _position: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(&raw mut half ) , ) ) )) ;
__v } ; let _other: *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  = & mut ( * this ) ; let _last: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_9 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_62 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( _other ) , { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& middle )) ;
__v } , _last , ) }   } ;
let mut rest : Rest_25 = Rest_25 { self_ : & mut ( * this ) , half : & mut half , } ;
;
let _dtor_rest = DestroyGuard::new(&raw mut rest) ;
;
std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(this ) , compare .copy_from() , ) ;
std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(&raw mut half ) , compare .copy_from() , ) ;
std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::merge_70_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut half ) , compare .copy_from() , ) ;
} unsafe fn __new_75_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let args =  args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_25 { pub self_ : *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ , pub half : *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ , }
impl Destructible for Rest_25 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Rest_25;
        {
            temporary!(__tmp_10: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = { let mut __v: std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_10 = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(&raw mut ( * ( * this ) . self_ ) ) , ) ) )) ;
__v } ;
                let _other: *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  = ( * this ) . half ;
                std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::splice_58 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( _other ) , )
            }
        };
    }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1_2(this: *mut Self, args_0: *const [ libc::c_char ; 2] , args_1: RvalueRef<*mut ::libc::c_void >, ) { let args_1 =  args_1.as_ptr() as *mut *mut ::libc::c_void  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); pair_construct_26 ( &raw mut (*this).value , args_0 , RvalueRef ::bind ( args_1 ) , ) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_1_5(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace( &mut ( * key )  , vec![0]) ) ;
std_unique_ptr_int__std_default_delete_int__::construct_1(&raw mut (*&raw mut (*this).value).1) ;
} ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_2_3(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<*mut i32 >, ) { let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let args =  args.as_ptr() as *mut *mut i32  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace( &mut ( * key )  , vec![0]) ) ;
std_unique_ptr_int__std_default_delete_int__::constructor_3_2(&raw mut (*&raw mut (*this).value).1,   * args   ) ;
} ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_2_4(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let args =  args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace( &mut ( * key )  , vec![0]) ) ;
std_unique_ptr_int__std_default_delete_int__::constructor_6(&raw mut (*&raw mut (*this).value).1, RvalueRef::bind(args )) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        Vec<libc::c_char>,
        std_unique_ptr_int__std_default_delete_int__,
    ),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
} }
pub unsafe fn __cpp2rust_tree_next_28(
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
pub unsafe fn __cpp2rust_tree_previous_29(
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
pub unsafe fn __cpp2rust_tree_replace_30(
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
pub unsafe fn __cpp2rust_tree_rotate_left_31(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_30(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_32(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_30(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_33(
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
                __cpp2rust_tree_rotate_left_31(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_32(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_32(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_31(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_34(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_35(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if (link) == ((*header).left) {
        (*header).left = if ((*header).left) == ((*header).right) {
            header
        } else {
            __cpp2rust_tree_next_28(link)
        };
        if ((*header).left) == (header) {
            (*header).right = header;
        }
    } else if (link) == ((*header).right) {
        (*header).right = __cpp2rust_tree_previous_29(link);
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
        __cpp2rust_tree_replace_30(header, link, child);
    } else {
        let mut next: *mut std___cpp2rust_tree_link = (*link).right;
        'loop_: while !(((*next).left).is_null()) {
            next = (*next).left;
        }
        child = (*next).right;
        was_black = !((*next).red);
        if ((*next).parent) == (link) {
            parent = next;
        } else {
            parent = (*next).parent;
            __cpp2rust_tree_replace_30(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_30(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_34((child).cast_const()))
    {
        if (child) == ((*parent).left) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_31(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_34(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_34(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_34(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_32(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_31(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_32(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_34(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_34(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_34(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_31(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_32(header, parent);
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ ) ) . value as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_28 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_28 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Pointer = *const (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(
        Vec<libc::c_char>,
        std_unique_ptr_int__std_default_delete_int__,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn extract_51 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::find_56 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_11: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_11 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_36 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_11 ) , ) }   } { __return .write ( <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() ) ;
return ;
;
} std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_2(__return, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) , LvalueRef::bind(& ( * this ) . allocator_ )) ;
return ;
;
} pub unsafe fn insert_52 ( this: LvalueRef<Self> , __return: *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ , node: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let node =  node.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; { if std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::empty ( LvalueRef::bind(&raw const ( * node ) ) , ) { __return .write ( std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { position : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this ) , ) , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind (  (std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind(&raw const ( * node ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)   ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { { (&raw mut (*__return).position).write(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind (  (std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::value ( LvalueRef::bind(&raw const ( * node ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)   ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
(&raw mut (*__return).inserted).write(false ) ;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_3(&raw mut (*__return).node, RvalueRef::bind(node )) ;
} ;
return ;
;
} __return .write ( std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ { position : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this ) , parent , std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__release ( LvalueRef::bind(&raw mut ( * node ) ) , ) , ) , inserted : true , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >::default() , } ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; __cpp2rust_tree_erase_35 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_12 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) }   } { 'for_body: { { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_13 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_29 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_33 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; { return { temporary!(__tmp_14: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_14, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_14 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____   , ) ;
link = left ;
} } pub unsafe fn emplace_45_const_char__ref_arr2arr_nullptr_t ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , args_0 : *const [ libc::c_char ; 2] , args_1: RvalueRef<*mut ::libc::c_void >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let args_1 =  args_1.as_ptr() as *mut *mut ::libc::c_void  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_const_char__ref_arr2arr_nullptr_t ( LvalueRef::bind(( this ) .cast_const() ) , args_0 , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_char__ref_arr2arr_nullptr_t ( this: LvalueRef<Const<Self>> , args_0 : *const [ libc::c_char ; 2] , args_1: RvalueRef<*mut ::libc::c_void >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let args_1 =  args_1.as_ptr() as *mut *mut ::libc::c_void  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , args_0 , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_ptr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, args_2: RvalueRef<*mut i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; let args_2 =  args_2.as_ptr() as *mut *mut i32  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__class_std_unique_ptr_int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, args_2: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; let args_2 =  args_2.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_18 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_unique_ptr_int___value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_unique_ptr_int___value_compare {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ , }
impl std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_15: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_15, std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_15 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_16 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_36 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) }   } { std::process::abort() ;
} return LvalueRef ::bind ( & mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , )   ).1 ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn emplace_8_class_std_basic_string_char__class_std_unique_ptr_int__0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_class_std_basic_string_char__class_std_unique_ptr_int_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
return ;
;
} pub unsafe fn try_emplace_11_int_ptr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<*mut i32 >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let args =  args.as_ptr() as *mut *mut i32  ; std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_class_std_basic_string_char__int_ptr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
return ;
;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} pub unsafe fn insert_or_assign_13_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = & position ; temporary!(__tmp_17 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_ne_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_17 ) , ) }   } { assign!((  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , )   ).1  = RvalueRef(  * value   )) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::emplace_8_class_std_basic_string_char__class_std_unique_ptr_int__0 ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_18: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  =   { temporary!(__tmp_18 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_18 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char__int_ptr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<*mut i32 >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let args =  args.as_ptr() as *mut *mut i32  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_19: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  =   { temporary!(__tmp_19 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__int_ptr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_19 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char__class_std_unique_ptr_int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let args =  args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_20: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____  =   { temporary!(__tmp_20 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char__class_std_unique_ptr_int_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_20 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Shape_ {
    __empty: EmptyObject,
}
impl std_default_delete_Shape_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Shape) {
        let this = this.as_ptr() as *const std_default_delete_Shape_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Shape>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut Shape;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Rect_ {
    __empty: EmptyObject,
}
impl std_default_delete_Rect_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Rect) {
        let this = this.as_ptr() as *const std_default_delete_Rect_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Rect>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut Shape;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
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
    pub unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let other =
            other.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut p: *mut i32 = (*this).pointer_;
        (*this).pointer_ = (*other).pointer_;
        (*other).pointer_ = p;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_ {
    pub pointer_: *mut Rect,
}
impl std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Rect) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Rect) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_;
        let mut deleter: std_default_delete_Rect_ = <std_default_delete_Rect_>::default();
        std_default_delete_Rect_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Shape,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut Shape,
        _a1: LvalueRef<std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub pointer_: *mut Shape,
}
impl std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Shape) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Shape) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let mut deleter: std_default_delete_Shape_ = <std_default_delete_Shape_>::default();
        std_default_delete_Shape_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Shape) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let mut old: *mut Shape = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let other = other.as_ptr()
            as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let mut p: *mut Shape = (*this).pointer_;
        (*this).pointer_ = (*other).pointer_;
        (*other).pointer_ = p;
    }
    pub unsafe fn __assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1(
        this: LvalueRef<Self>,
        mut p: *mut Shape,
        _a1: LvalueRef<std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_;
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_2_3(this: *mut Self, mut _a0: *mut ::libc::c_void) {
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
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let _other: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__swap(
                LvalueRef::bind(&raw mut (*this).data_),
                LvalueRef::bind(_other),
            )
        };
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
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Shape) {
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Rect__std_default_delete_Rect__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Rect__std_default_delete_Rect__;
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_2(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_Rect__std_default_delete_Rect__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut Shape,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Shape__std_default_delete_Shape__ {
    data_: std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_,
}
impl std_unique_ptr_Shape__std_default_delete_Shape__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Shape__std_default_delete_Shape__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Shape {
        let this = this.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Shape {
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        let mut p: *mut Shape = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) {
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        let other = other.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        {
            let _other: *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__swap(
                LvalueRef::bind(&raw mut (*this).data_),
                LvalueRef::bind(_other),
            )
        };
    }
}
impl Destructible for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Shape = (*this).data_.pointer_;
                std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    ) -> LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__> {
        let this = this.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        let other = other.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Shape = std_unique_ptr_Shape__std_default_delete_Shape__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Shape_ptr__std_default_delete_Shape___true_::__assign_8_struct_Shape_ptr_struct_std_default_delete_struct_Shape__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_Rect__std_default_delete_Rect__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Rect) {
        std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Rect__std_default_delete_Rect__ {
    data_: std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_,
}
impl std_unique_ptr_Rect__std_default_delete_Rect__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Rect {
        let this = this.as_ptr() as *mut std_unique_ptr_Rect__std_default_delete_Rect__;
        let mut p: *mut Rect = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_Rect__std_default_delete_Rect__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Rect__std_default_delete_Rect__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Rect = (*this).data_.pointer_;
                std___unique_ptr_data_Rect_ptr__std_default_delete_Rect___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn swap_38(
    a: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    b: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let a = a.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let b = b.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    std_unique_ptr_int__std_default_delete_int__::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn swap_39(
    a: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
    b: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
) {
    let a = a.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
    let b = b.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
    std_unique_ptr_Shape__std_default_delete_Shape__::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn make_unique_40(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: LvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn make_unique_41(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn make_unique_42(
    __return: *mut std_unique_ptr_Rect__std_default_delete_Rect__,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut i32;
    std_unique_ptr_Rect__std_default_delete_Rect__::constructor_3_1(__return, {
        let __p: *mut Rect = Box::leak(Box::new(<Rect>::zero_init()));
        Rect::constructor_1(__p, *args_0, *args_1);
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
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        value: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(value )) ;
    }
}
static mut trivial__44: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub __base: std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_,
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn operator_arrow_23(
        this: LvalueRef<Self>,
    ) -> *mut std_unique_ptr_int__std_default_delete_int__ {
        let this = this.as_ptr() as *mut std_optional_std_unique_ptr_int__std_default_delete_int___;
        return &raw mut (*(&raw const (*this).__base.anon_43.value_)
            .cast_mut()
            .cast::<std_unique_ptr_int__std_default_delete_int__>());
    }
    pub unsafe fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut std_optional_std_unique_ptr_int__std_default_delete_int___;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_43.value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>()),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        (&raw mut (*this).anon_43).write(unsafe { std::mem::zeroed() });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            (&raw const (*(&raw mut (*this).anon_43)).value_)
                .cast_mut()
                .cast::<std_unique_ptr_int__std_default_delete_int__>(),
            RvalueRef::bind(args),
        );
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_43 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<std_unique_ptr_int__std_default_delete_int__>,
}
impl Default for anon_43 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {
    pub anon_43: anon_43,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_ {}
impl Destructible
    for std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_cpp2rust_optional_storage_std_unique_ptr_int__std_default_delete_int____false_  ;
        if (*this).has_value_ {
            <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                LvalueRef::bind(
                    &raw mut (*(&raw const (*this).anon_43.value_)
                        .cast_mut()
                        .cast::<std_unique_ptr_int__std_default_delete_int__>()),
                ),
            );
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_43));
    }
}
impl std_optional_std_unique_ptr_int__std_default_delete_int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__
{
    c: CxxVector<std_unique_ptr_int__std_default_delete_int__>,
    comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
}
impl std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__ { pub unsafe fn constructor_2(this: *mut Self, compare: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool > >>, ) { let compare =  compare.as_ptr() as *const FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool >  ; Constructor::construct( &raw mut (*this).c , ()) ;
(&raw mut (*this).comp).write(( * compare ) .copy_from() ); } pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >> { let this =  this.as_ptr() as *const std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__  ; return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) { let this =  this.as_ptr() as *mut std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__  ; let value =  value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; CxxVector::push_back((& mut ( * this ) . c ).bind_lvalue(), (value ).bind_rvalue()) ;
{ temporary!(__tmp_21: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());temporary!(__tmp_22: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());  { temporary!(__tmp_21 = (( * this ) . c ).begin() ); temporary!(__tmp_22 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool >  = ( * this ) . comp .copy_from() ; push_heap_51 ( ParameterObject::bind(& mut __tmp_21) , ParameterObject::bind(& mut __tmp_22) , _comp , ) }   } ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__  ; Constructor::construct( &raw mut (*this).c , ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
(&raw mut (*this).comp).write(( * _a0 ) . comp .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Shape {
    pub __vptr: VPtr<Shape_VTable>,
}
pub struct Shape_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut Shape, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut Shape),
    pub __destroy: unsafe fn(*mut Shape),
    pub area: unsafe fn(LvalueRef<Const<Shape>>) -> i32,
}
impl Shape {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Shape>(c"5Shape"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        area: |__this| pure_virtual_call(),
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Shape>>) -> i32 {
        let __f = (*(this.as_ptr() as *const Shape)).__vptr.get().area;
        __f(this)
    }
}
impl Shape {
    unsafe fn delete_virtual(__p: *mut Shape) {
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Shape {
    unsafe fn destroy_virtual(this: LvalueRef<Shape>) {
        let __p = this.as_ptr() as *mut Shape;
        let __p = __p as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Shape {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Shape>>) {
        let _a0 = _a0.as_ptr() as *const Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
    }
}
impl Destructible for Shape {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Shape;
        (&raw mut (*this).__vptr).write(VPtr::new(&Shape::__VTABLE_0));
        libc::printf(c"~".as_ptr() as *const libc::c_char);
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Sq {
    pub __base: Shape,
    pub s: i32,
}
impl Sq {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Sq>(c"2Sq"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Sq, __base) as *mut Sq;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Sq>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Sq, __base) as *mut Sq;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Sq, __base) as *mut Sq;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Sq::area(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const Shape, Sq, __base) as *const Sq,
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Sq>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Sq, __base) as *const Shape,
        ))
    }
}
impl Sq {
    unsafe fn delete_virtual(__p: *mut Sq) {
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Sq {
    unsafe fn destroy_virtual(this: LvalueRef<Sq>) {
        let __p = this.as_ptr() as *mut Sq;
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Sq {
    pub unsafe fn constructor_1(this: *mut Self, mut s: i32) {
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write(s);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Sq;
        return ((*this).s) * ((*this).s);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Sq>>) {
        let _a0 = _a0.as_ptr() as *const Sq;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Sq>) {
        let _a0 = _a0.as_ptr() as *mut Sq;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Sq::__VTABLE_0));
        (&raw mut (*this).s).write((*_a0).s);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Rect {
    pub __base: Shape,
    pub a: i32,
    pub b: i32,
}
impl Rect {
    const __VTABLE_0: Shape_VTable = Shape_VTable {
        __type: TypeInfo::of::<Rect>(c"4Rect"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, Rect, __base) as *mut Rect;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Rect>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, Rect, __base) as *mut Rect;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, Rect, __base) as *mut Rect;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        area: |__this| unsafe {
            Rect::area(LvalueRef::bind(
                derived_ptr!(__this.as_ptr() as *const Shape, Rect, __base) as *const Rect,
            ))
        },
    };
    pub unsafe fn area_virtual(this: LvalueRef<Const<Rect>>) -> i32 {
        Shape::area_virtual(LvalueRef::bind(
            base_ptr!(this.as_ptr() as *const Rect, __base) as *const Shape,
        ))
    }
}
impl Rect {
    unsafe fn delete_virtual(__p: *mut Rect) {
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Rect {
    unsafe fn destroy_virtual(this: LvalueRef<Rect>) {
        let __p = this.as_ptr() as *mut Rect;
        let __p = base_ptr!(__p, __base) as *mut Shape;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Rect {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        Shape::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rect::__VTABLE_0));
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).b).write(b);
    }
    pub unsafe fn area(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Rect;
        return ((*this).a) * ((*this).b);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Rect>>) {
        let _a0 = _a0.as_ptr() as *const Rect;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rect::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Rect>) {
        let _a0 = _a0.as_ptr() as *mut Rect;
        Shape::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Rect::__VTABLE_0));
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).b).write((*_a0).b);
    }
}
pub unsafe fn show_52(
    c: LvalueRef<Const<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
) {
    let c = c.as_ptr() as *const CxxVector<std_unique_ptr_int__std_default_delete_int__>;
    {
        let mut __begin0: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> =
            (*c).begin();
        let mut __end0: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> =
            (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let p: *const std_unique_ptr_int__std_default_delete_int__ =
                &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const std_unique_ptr_int__std_default_delete_int__));
            libc::printf(
                c"%d ".as_ptr() as *const libc::c_char,
                if std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
                    &raw const (*p),
                )) {
                    *((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                        LvalueRef::bind(&raw const (*p)),
                    ))
                    .as_ptr() as *mut i32)
                } else {
                    -1_i32
                },
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_53(
    c: LvalueRef<Const<std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >>,
) {
    let c =  c.as_ptr() as *const std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ;
    {
        let mut __begin0 : std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ = std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_20 ( LvalueRef::bind(&raw const ( * c ) ) , ) ;
        let mut __end0 : std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ = std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_23 ( LvalueRef::bind(&raw const ( * c ) ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_  = & __begin0 ;
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        } {
            'for_body: {
                let p : *const std_unique_ptr_int__std_default_delete_int__ = & ( * ((std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__ ) ) ;
                libc::printf(
                    c"%d ".as_ptr() as *const libc::c_char,
                    if std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
                        &raw const (*p),
                    )) {
                        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind(&raw const (*p)),
                        ))
                        .as_ptr() as *mut i32)
                    } else {
                        -1_i32
                    },
                );
            }
            std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn show_54(
    c: LvalueRef<Const<std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ >>,
) {
    let c =  c.as_ptr() as *const std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ;
    {
        let mut __begin0 : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_20 ( LvalueRef::bind(&raw const ( * c ) ) , ) ;
        let mut __end0 : std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ = std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_23 ( LvalueRef::bind(&raw const ( * c ) ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_  = & __begin0 ;
            operator_ne_23(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        } {
            'for_body: {
                let p : *const std_unique_ptr_int__std_default_delete_int__ = & ( * ((std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__ ) ) ;
                libc::printf(
                    c"%d ".as_ptr() as *const libc::c_char,
                    if std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
                        &raw const (*p),
                    )) {
                        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind(&raw const (*p)),
                        ))
                        .as_ptr() as *mut i32)
                    } else {
                        -1_i32
                    },
                );
            }
            std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        v,
        CxxVector<std_unique_ptr_int__std_default_delete_int__>,
        |v| Constructor::construct(v, ())
    );
    {
        temporary!(__tmp_24: [ i32 ; 7] = ZeroInitialization::zero_init());
        temporary!(__tmp_23: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_23 = CxxInitializerList::new(
                temporary!(__tmp_24 = [5, 3, 3, 8, 1, 8, 2,]) as *const i32,
                7
            )
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut i: i32 = *__begin1;
            {
                temporary!(__tmp_25: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
                CxxVector::push_back(
                    (&mut v).bind_lvalue(),
                    (temporary!(
                        __tmp_25,
                        make_unique_40(&raw mut __tmp_25, LvalueRef::bind(&mut i),)
                    ))
                    .bind_rvalue(),
                )
            };
        }
    }
    let mut less: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    > = FnPtr::<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >::new(
        |a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
         b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>|
         -> bool {
            unsafe {
                let a = a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
                let b = b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
                return (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                    LvalueRef::bind(&raw const (*a)),
                ))
                .as_ptr() as *mut i32))
                    < (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                        LvalueRef::bind(&raw const (*b)),
                    ))
                    .as_ptr() as *mut i32));
            }
        },
    );
    {
        temporary!(__tmp_26: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_26 = (v).begin());
            temporary!(__tmp_27 = (v).end());
            sort_55(
                ParameterObject::bind(&mut __tmp_26),
                ParameterObject::bind(&mut __tmp_27),
                less.copy_from(),
            )
        }
    };
    show_52(LvalueRef::bind(&v));
    {
        temporary!(__tmp_30: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        CxxVector::erase_range((& mut v ).bind_lvalue(), (temporary!(__tmp_28, Constructor::construct( &raw mut __tmp_28 , ((temporary!(__tmp_29,   { temporary!(__tmp_30 = (v ).begin() ); temporary!(__tmp_31 = (v ).end() ); unique_56 ( &raw mut __tmp_29 , ParameterObject::bind(& mut __tmp_30) , ParameterObject::bind(& mut __tmp_31) , FnPtr::<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool >::new ( | a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, | -> bool { unsafe { let a =  a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__  ; let b =  b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__  ; return   (   * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut i32 )   ) == (   * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *mut i32 )   )   ;
} } ) , ) }   )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_32, Constructor::construct( &raw mut __tmp_32 , ((& mut ((v ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    show_52(LvalueRef::bind(&v));
    {
        temporary!(__tmp_35: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        CxxVector::erase_range((& mut v ).bind_lvalue(), (temporary!(__tmp_33, Constructor::construct( &raw mut __tmp_33 , ((temporary!(__tmp_34,   { temporary!(__tmp_35 = (v ).begin() ); temporary!(__tmp_36 = (v ).end() ); remove_if_57 ( &raw mut __tmp_34 , ParameterObject::bind(& mut __tmp_35) , ParameterObject::bind(& mut __tmp_36) , FnPtr::<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>,) -> bool >::new ( | p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__ >>, | -> bool { unsafe { let p =  p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__  ; return   (   * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * p ) ) , ) ).as_ptr() as *mut i32 )   ) == ( 3 )   ;
} } ) , ) }   )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_37, Constructor::construct( &raw mut __tmp_37 , ((& mut ((v ).end() )).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    show_52(LvalueRef::bind(&v));
    {
        temporary!(__tmp_38: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> =
                ZeroInitialization::zero_init();
            {
                temporary!(__tmp_38 = (v).begin());
                temporary!(
                    __tmp_39,
                    Addition::addition(
                        &raw mut __tmp_39,
                        (temporary!(__tmp_40 = (v).begin())).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_41 = (v).end());
                rotate_58(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_38),
                    ParameterObject::bind(&mut __tmp_39),
                    ParameterObject::bind(&mut __tmp_41),
                )
            };
        }
    };
    show_52(LvalueRef::bind(&v));
    {
        temporary!(__tmp_42: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_42 = (v).begin());
            temporary!(__tmp_43 = (v).end());
            make_heap_59(
                ParameterObject::bind(&mut __tmp_42),
                ParameterObject::bind(&mut __tmp_43),
                less.copy_from(),
            )
        }
    };
    {
        temporary!(__tmp_44: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_44 = (v).begin());
            temporary!(__tmp_45 = (v).end());
            pop_heap_60(
                ParameterObject::bind(&mut __tmp_44),
                ParameterObject::bind(&mut __tmp_45),
                less.copy_from(),
            )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*(v).back()),
        )))
        .as_ptr() as *mut i32),
    );
    {
        temporary!(__tmp_47: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_46,
                Constructor::construct(
                    &raw mut __tmp_46,
                    ((temporary!(
                        __tmp_47,
                        Addition::addition(
                            &raw mut __tmp_47,
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_48, {
                temporary!(__tmp_49 = 42);
                make_unique_41(&raw mut __tmp_48, RvalueRef::bind(&mut __tmp_49))
            }))
            .bind_rvalue(),
        )
    };
    show_52(LvalueRef::bind(&v));
    object!(d,  std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  , |d| { temporary!(__tmp_50: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());temporary!(__tmp_51: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());temporary!(__tmp_52: CxxAllocator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_5_1(d,   { temporary!(__tmp_50 = (v ).begin() ); make_move_iterator_3 ( ParameterObject::bind(& mut __tmp_50) , ) }   ,   { temporary!(__tmp_51 = (v ).end() ); make_move_iterator_3 ( ParameterObject::bind(& mut __tmp_51) , ) }   , LvalueRef::bind(temporary!(__tmp_52 = CxxAllocator::zero_init() ) ))  });
    show_53(LvalueRef::bind(&d));
    show_52(LvalueRef::bind(&v));
    object!(l, std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_1());
    {
        let _first: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  = std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::begin_19 ( LvalueRef::bind(&raw mut d ) , ) ;
        let _last: std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  = std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::end_22 ( LvalueRef::bind(&raw mut d ) , ) ;
        move_61(_first, _last, back_inserter_1(LvalueRef::bind(&mut l)))
    };
    std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::sort_73_class__lambda_at_unique_ptr_algorithms_cpp_41_15_ ( LvalueRef::bind(&raw mut l ) , less .copy_from() , ) ;
    show_54(LvalueRef::bind(&l));
    object!(m, std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::constructor_1());
    {
        temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _other: *mut std_unique_ptr_int__std_default_delete_int__  =  (std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::front_36 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__   ;
            assign!(( * ((  { temporary!(__tmp_53 = std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_53 ) , ) }   ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) )  = RvalueRef(*_other))
        }
    };
    {
        temporary!(__tmp_54: *mut ::libc::c_void = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_54 = std::ptr::null_mut());
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::emplace_45_const_char__ref_arr2arr_nullptr_t ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , & std::mem::transmute(*b"b\0") , RvalueRef ::bind ( & mut __tmp_54 ) , )
            };
        }
    };
    {
        temporary!(__tmp_55: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: *mut i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
            {
                temporary!(
                    __tmp_55 = std::slice::from_raw_parts(
                        c"c".as_ptr(),
                        (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                temporary!(__tmp_56 = Box::leak(Box::new(7)) as *mut i32);
                std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::try_emplace_11_int_ptr ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_55 ) , RvalueRef ::bind ( & mut __tmp_56 ) , )
            };
        }
    };
    {
        temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_, bool)  = ZeroInitialization::zero_init();
            {
                let __object = &raw mut m;
                temporary!(
                    __tmp_57 = std::slice::from_raw_parts(
                        c"b".as_ptr(),
                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                temporary!(__tmp_58, {
                    temporary!(__tmp_59 = 9);
                    make_unique_41(&raw mut __tmp_58, RvalueRef::bind(&mut __tmp_59))
                });
                std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::insert_or_assign_13_class_std_unique_ptr_int_ ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_57 ) , RvalueRef ::bind ( & mut __tmp_58 ) , )
            };
        }
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_  = & __begin1 ;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let __decomp_62 : *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ) ) ;
                let k: *const Vec<libc::c_char> = &mut *(*__decomp_62).get_mut::<0>();
                let p: *mut std_unique_ptr_int__std_default_delete_int__ =
                    &mut *(*__decomp_62).get_mut::<1>();
                libc::printf(
                    c"%s=%d ".as_ptr() as *const libc::c_char,
                    (*k).as_ptr(),
                    *((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                        LvalueRef::bind(&raw const (*p)),
                    ))
                    .as_ptr() as *mut i32),
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(node,  std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____  , |node| { temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_60 = std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::extract_51 ( LvalueRef::bind(&raw mut m . __base ) , node , LvalueRef ::bind ( & mut __tmp_60 ) , ) }    });
    match ( ((std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::key_10_struct_std_pair_const_class_std_basic_string_char___class_std_unique_ptr_int___ ( LvalueRef::bind(&raw const node ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_61,) => { {let mut __s = ::std::slice::from_raw_parts( c"z" .as_ptr()  , libc::strlen( c"z" .as_ptr()  )).to_vec(); __s.push(0); (  * __tmp_61   ) = __s;} } } ;
    {
        temporary!(__tmp_62: std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_62, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::insert_52 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_62 , RvalueRef ::bind ( & mut node ) , ) );
        }
    };
    {
        temporary!(__tmp_63: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%d %zu\n" .as_ptr() as *const libc::c_char ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((  { temporary!(__tmp_63 = std::slice::from_raw_parts( c"z" .as_ptr()  , (0..).take_while(|&i| *(c"z" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____::at_6 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_63 ) , ) }   ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 )     ,   std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::size ( LvalueRef::bind(&raw const m . __base ) , )   , )
    };
    object!(
        shapes,
        CxxVector<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |shapes| Constructor::construct(shapes, ())
    );
    &mut *CxxVector::emplace_back(
        (&mut shapes).bind_lvalue(),
        (<RvalueRef<*mut Sq>>::bind(
            &mut ({
                let __p: *mut Sq = Box::leak(Box::new(<Sq>::zero_init()));
                Sq::constructor_1(__p, 3);
                __p
            }),
        ),),
    );
    {
        temporary!(__tmp_66: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_67: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_65: std_unique_ptr_Rect__std_default_delete_Rect__ = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std_unique_ptr_Shape__std_default_delete_Shape__ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut shapes).bind_lvalue(),
            (temporary!(
                __tmp_64,
                std_unique_ptr_Shape__std_default_delete_Shape__::constructor_7_2(
                    &raw mut __tmp_64,
                    RvalueRef::bind(temporary!(__tmp_65, {
                        temporary!(__tmp_66 = 2);
                        temporary!(__tmp_67 = 5);
                        make_unique_42(
                            &raw mut __tmp_65,
                            RvalueRef::bind(&mut __tmp_66),
                            RvalueRef::bind(&mut __tmp_67),
                        )
                    }))
                )
            ))
            .bind_rvalue(),
        )
    };
    &mut *CxxVector::emplace_back(
        (&mut shapes).bind_lvalue(),
        (<RvalueRef<*mut Sq>>::bind(
            &mut ({
                let __p: *mut Sq = Box::leak(Box::new(<Sq>::zero_init()));
                Sq::constructor_1(__p, 1);
                __p
            }),
        ),),
    );
    {
        temporary!(__tmp_68: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_68 = (shapes).begin());
            temporary!(__tmp_69 = (shapes).end());
            stable_sort_generic_63(
                ParameterObject::bind(&mut __tmp_68),
                ParameterObject::bind(&mut __tmp_69),
                lambda!(
                    Generic,
                    {},
                    |a: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
                     b: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>|
                     -> bool {
                        let a = a.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
                        let b = b.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
                        return   ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) .cast_const() ) ) , ) ) < ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * b ) ) , ) ) .cast_const() ) ) , ) )   ;
                    },
                    |a: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
                     b: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>|
                     -> bool {
                        let a = a.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
                        let b =
                            b.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
                        return   ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) .cast_const() ) ) , ) ) < ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * b ) ) , ) ) .cast_const() ) ) , ) )   ;
                    },
                    |a: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                     b: LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>|
                     -> bool {
                        let a =
                            a.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
                        let b = b.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
                        return   ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) .cast_const() ) ) , ) ) < ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * b ) ) , ) ) .cast_const() ) ) , ) )   ;
                    },
                    |a: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                     b: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>|
                     -> bool {
                        let a =
                            a.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
                        let b =
                            b.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
                        return   ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) .cast_const() ) ) , ) ) < ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * b ) ) , ) ) .cast_const() ) ) , ) )   ;
                    }
                ),
            )
        }
    };
    {
        temporary!(__tmp_70: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_70 = (shapes).begin());
            temporary!(__tmp_71 = (shapes).end());
            accumulate_64(
                ParameterObject::bind(&mut __tmp_70),
                ParameterObject::bind(&mut __tmp_71),
                0,
                lambda!(Generic, {}, |mut n: i32,
                                      s: LvalueRef<
                    std_unique_ptr_Shape__std_default_delete_Shape__,
                >|
                 -> i32 {
                    let s = s.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
                    return   (   ( n ) * ( 10 )   ) + ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * s ) ) , ) ) .cast_const() ) ) , ) )   ;
                }),
            )
        })
    };
    object!(
        it,
        RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |it| {
            temporary!(__tmp_72: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
            temporary!(__tmp_73: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_72 = (shapes).begin());
                temporary!(__tmp_73 = (shapes).end());
                partition_65(
                    it,
                    ParameterObject::bind(&mut __tmp_72),
                    ParameterObject::bind(&mut __tmp_73),
                    lambda!(Generic, {}, |s: LvalueRef<
                        std_unique_ptr_Shape__std_default_delete_Shape__,
                    >|
                     -> bool {
                        let s = s.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
                        return   ( Shape::area_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_Shape__std_default_delete_Shape__ :: operator_arrow ( LvalueRef::bind(&raw const ( * s ) ) , ) ) .cast_const() ) ) , ) ) > ( 5 )   ;
                    }),
                )
            }
        }
    );
    {
        temporary!(__tmp_74: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut shapes).bind_lvalue(),
            (temporary!(
                __tmp_74,
                Constructor::construct(&raw mut __tmp_74, ((&mut it).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_75,
                Constructor::construct(
                    &raw mut __tmp_75,
                    ((&mut ((shapes).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    libc::printf(c" %zu\n".as_ptr() as *const libc::c_char, (shapes).size());
    let mut cmp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    > = FnPtr::<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >::new(
        |a: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
         b: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>|
         -> bool {
            unsafe {
                let a = a.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
                let b = b.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
                return (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                    LvalueRef::bind(&raw const (*a)),
                ))
                .as_ptr() as *mut i32))
                    > (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                        LvalueRef::bind(&raw const (*b)),
                    ))
                    .as_ptr() as *mut i32));
            }
        },
    );
    object!(q, std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::constructor_2(LvalueRef::bind(& cmp )));
    {
        temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut q;
            temporary!(__tmp_76, {
                temporary!(__tmp_77 = 4);
                make_unique_41(&raw mut __tmp_76, RvalueRef::bind(&mut __tmp_77))
            });
            std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::push_18 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_76 ) , )
        }
    };
    {
        temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_78: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut q;
            temporary!(__tmp_78, {
                temporary!(__tmp_79 = 2);
                make_unique_41(&raw mut __tmp_78, RvalueRef::bind(&mut __tmp_79))
            });
            std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::push_18 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_78 ) , )
        }
    };
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_priority_queue_std_unique_ptr_int__std_default_delete_int____std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_______lambda_at_unique_ptr_algorithms_cpp_92_14__::top ( LvalueRef::bind(&raw const q ) , ) ).as_ptr() as *const std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 )     , ) ;
    object!(
        o,
        std_optional_std_unique_ptr_int__std_default_delete_int___,
        |o| {
            temporary!(__tmp_81: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_80: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            std_optional_std_unique_ptr_int__std_default_delete_int___::constructor_6_1(
                o,
                RvalueRef::bind(temporary!(__tmp_80, {
                    temporary!(__tmp_81 = 6);
                    make_unique_41(&raw mut __tmp_80, RvalueRef::bind(&mut __tmp_81))
                })),
            )
        }
    );
    object!(
        taken,
        std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
            &mut (*((std_optional_std_unique_ptr_int__std_default_delete_int___::operator_deref_25(
                LvalueRef::bind(&raw mut o),
            ))
            .as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__))
        ))
    );
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const taken ) , ) ).as_ptr() as *mut i32 )     ,     ( ( std_unique_ptr_int__std_default_delete_int__::get ( LvalueRef::bind(&raw const ( * ( std_optional_std_unique_ptr_int__std_default_delete_int___ :: operator_arrow_23 ( LvalueRef::bind(&raw mut o ) , ) ) .cast_const() ) ) , ) ).is_null() ) as i32     , ) ;
    object!(
        nested,
        CxxVector<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
        |nested| Constructor::construct(nested, (2_usize,))
    );
    CxxVector::push_back(
        (&mut *(nested).element(0_usize)).bind_lvalue(),
        (&mut taken).bind_rvalue(),
    );
    CxxVector::resize((&mut nested).bind_lvalue(), 10_usize);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*(*(nested).element(0_usize)).element(0_usize)),
        )))
        .as_ptr() as *mut i32),
    );
    0
}pub unsafe fn move_61 ( mut first : std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ , mut last : std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ , mut out : std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ , ) -> std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____{
    'loop_: while {
        let _a: *const std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_  = & first ;
        operator_ne_21(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let _value: *mut std_unique_ptr_int__std_default_delete_int__  = & mut ( * ((std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ;
                std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ ) ) ) , RvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int_____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        std___cpp2rust_deque_iterator_std_unique_ptr_int__std_default_delete_int____false_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    return out;
}
pub unsafe fn iter_swap_66(
    a: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    b: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let b = b.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    {
        let _a: *mut std_unique_ptr_int__std_default_delete_int__ =
            &mut (*((Indirection::indirection((a).bind_lvalue_const())).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__));
        let _b: *mut std_unique_ptr_int__std_default_delete_int__ =
            &mut (*((Indirection::indirection((b).bind_lvalue_const())).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__));
        swap_38(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn iter_swap_67(
    a: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    b: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
) {
    let a =
        a.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    let b =
        b.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    {
        let _a: *mut std_unique_ptr_Shape__std_default_delete_Shape__ =
            &mut (*((Indirection::indirection((a).bind_lvalue_const())).as_ptr()
                as *mut std_unique_ptr_Shape__std_default_delete_Shape__));
        let _b: *mut std_unique_ptr_Shape__std_default_delete_Shape__ =
            &mut (*((Indirection::indirection((b).bind_lvalue_const())).as_ptr()
                as *mut std_unique_ptr_Shape__std_default_delete_Shape__));
        swap_39(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn remove_if_57(
    __return: *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut pred: FnPtr<fn(LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>) -> bool>,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut std_unique_ptr_int__std_default_delete_int__)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(
        out,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |out| Constructor::construct(out, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(pred.call(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__)),
            ))) {
                {
                    let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut std_unique_ptr_int__std_default_delete_int__));
                    assign!(
                        (*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                            as *mut std_unique_ptr_int__std_default_delete_int__)) =
                            RvalueRef(*_other)
                    )
                };
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn unique_56(
    __return: *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut pred: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(
        out,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |out| Constructor::construct(out, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                let _a: *const std_unique_ptr_int__std_default_delete_int__ =
                    &(*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                        as *mut std_unique_ptr_int__std_default_delete_int__));
                let _b: *const std_unique_ptr_int__std_default_delete_int__ =
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut std_unique_ptr_int__std_default_delete_int__));
                pred.call(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
                if NotEqualComparable::is_not_equal(
                    (&mut out).bind_lvalue_const(),
                    (first).bind_lvalue_const(),
                ) {
                    {
                        let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                            &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut std_unique_ptr_int__std_default_delete_int__));
                        assign!(
                            (*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                                as *mut std_unique_ptr_int__std_default_delete_int__)) =
                                RvalueRef(*_other)
                        )
                    };
                }
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
    Constructor::construct(__return, ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn rotate_58(
    __return: *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    middle: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let middle =
        middle.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(
        write,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |write| Constructor::construct(write, ((first).bind_lvalue_const(),))
    );
    object!(
        next_read,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |next_read| Constructor::construct(next_read, ((first).bind_lvalue_const(),))
    );
    {
        object!(
            read,
            RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
            |read| Constructor::construct(read, ((middle).bind_lvalue_const(),))
        );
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
                {
                    temporary!(__tmp_82: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
                    temporary!(__tmp_83: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_82,
                            Constructor::construct(
                                &raw mut __tmp_82,
                                ((&mut write).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_83,
                            Constructor::construct(
                                &raw mut __tmp_83,
                                ((&mut read).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_66(
                            ParameterObject::bind(&mut __tmp_82),
                            ParameterObject::bind(&mut __tmp_83),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    object!(
        result,
        RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
        |result| Constructor::construct(result, ((&mut write).bind_lvalue_const(),))
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut write).bind_lvalue_const(),
        (&mut next_read).bind_lvalue_const(),
    ) {
        object!(
            next_middle,
            RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
            |next_middle| Constructor::construct(
                next_middle,
                ((&mut next_read).bind_lvalue_const(),)
            )
        );
        CopyAssignable::copy_assign(
            (&mut next_read).bind_lvalue(),
            (&mut write).bind_lvalue_const(),
        )
        .as_ptr();
        {
            object!(
                read,
                RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
                |read| Constructor::construct(read, ((&next_middle).bind_lvalue_const(),))
            );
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
                    {
                        temporary!(__tmp_84: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
                        temporary!(__tmp_85: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_84,
                                Constructor::construct(
                                    &raw mut __tmp_84,
                                    ((&mut write).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_85,
                                Constructor::construct(
                                    &raw mut __tmp_85,
                                    ((&mut read).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_66(
                                ParameterObject::bind(&mut __tmp_84),
                                ParameterObject::bind(&mut __tmp_85),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
                }
                PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
            }
        }
    }
    Constructor::construct(__return, ((&result).bind_lvalue_const(),));
    return;
}
pub unsafe fn partition_65(
    __return: *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>,
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut pred: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (pred
        .spec::<fn(LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>) -> bool>(0)
        .call(LvalueRef::bind(
            &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut std_unique_ptr_Shape__std_default_delete_Shape__)),
        )))
    {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(
        it,
        RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>,
        |it| Constructor::construct(it, ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred
                .spec::<fn(LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>) -> bool>(0)
                .call(LvalueRef::bind(
                    &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut std_unique_ptr_Shape__std_default_delete_Shape__)),
                ))
            {
                {
                    temporary!(__tmp_86: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
                    temporary!(__tmp_87: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_86,
                            Constructor::construct(
                                &raw mut __tmp_86,
                                ((first).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_87,
                            Constructor::construct(
                                &raw mut __tmp_87,
                                ((&mut it).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_67(
                            ParameterObject::bind(&mut __tmp_86),
                            ParameterObject::bind(&mut __tmp_87),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn heap_rise_68(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(comp.call(
            LvalueRef::bind(
                &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr()),
            ),
            LvalueRef::bind(value),
        )) {
            break;
        }
        ({
            let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_other)
            )
        });
        hole = parent;
    }
    assign!(
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const()
        )
        .as_ptr()) = RvalueRef(*value)
    );
}
pub unsafe fn heap_rise_69(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(comp.call(
            LvalueRef::bind(
                &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr()),
            ),
            LvalueRef::bind(value),
        )) {
            break;
        }
        ({
            let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_other)
            )
        });
        hole = parent;
    }
    assign!(
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const()
        )
        .as_ptr()) = RvalueRef(*value)
    );
}
pub unsafe fn heap_adjust_70(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let value = value.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _a: *const std_unique_ptr_int__std_default_delete_int__ =
                &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
            let _b: *const std_unique_ptr_int__std_default_delete_int__ =
                &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
            comp.call(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            child.prefix_dec();
        }
        ({
            let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_other)
            )
        });
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        {
            let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_other)
            )
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_88: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_88,
                Constructor::construct(&raw mut __tmp_88, ((first).bind_lvalue_const(),))
            );
            heap_rise_69(
                ParameterObject::bind(&mut __tmp_88),
                hole,
                top,
                LvalueRef::bind(value),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn push_heap_51(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        object!(
            value,
            std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr())
            ))
        );
        {
            temporary!(__tmp_89: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_89,
                    Constructor::construct(&raw mut __tmp_89, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_68(
                    ParameterObject::bind(&mut __tmp_89),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp.copy_from(),
                )
            }
        };
    }
}
pub unsafe fn pop_heap_60(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        object!(
            value,
            std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr())
            ))
        );
        {
            let _other: *mut std_unique_ptr_int__std_default_delete_int__ =
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(0_isize)).bind_lvalue_const(),
                )
                .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_other)
            )
        };
        {
            temporary!(__tmp_90: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_90,
                    Constructor::construct(&raw mut __tmp_90, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_70(
                    ParameterObject::bind(&mut __tmp_90),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp.copy_from(),
                )
            }
        };
    }
}
pub unsafe fn make_heap_59(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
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
        let mut i: isize = (n) / (2_isize);
        'loop_: while (i) > (0_isize) {
            i.prefix_dec();
            object!(
                value,
                std_unique_ptr_int__std_default_delete_int__::constructor_6(RvalueRef::bind(
                    &mut (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const()
                    )
                    .as_ptr())
                ))
            );
            {
                temporary!(__tmp_91: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_91,
                        Constructor::construct(&raw mut __tmp_91, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_70(
                        ParameterObject::bind(&mut __tmp_91),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                        comp.copy_from(),
                    )
                }
            };
        }
    }
}
pub unsafe fn sort_55(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>>,
    mut comp: FnPtr<
        fn(
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
            LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
        ) -> bool,
    >,
) {
    let first =
        first.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    let last =
        last.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    {
        temporary!(__tmp_92: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_93: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_92,
                Constructor::construct(&raw mut __tmp_92, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_93,
                Constructor::construct(&raw mut __tmp_93, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (comp.copy_from())).bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_63(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    {
        temporary!(__tmp_94: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_94,
                Constructor::construct(&raw mut __tmp_94, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_95,
                Constructor::construct(&raw mut __tmp_95, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                 b: LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>|
                 -> bool {
                    let a = a.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
                    let b = b.as_ptr() as *const std_unique_ptr_Shape__std_default_delete_Shape__;
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                            LvalueRef<Const<std_unique_ptr_Shape__std_default_delete_Shape__>>,
                        ) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn accumulate_64(
    first: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut init: i32,
    mut op: FnPtr<Generic>,
) -> i32 {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            init = op .spec::<fn(i32 ,LvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__ >,) -> i32 >(0) .call ( init , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__ ) ) ) , ) ;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn allocator_allocate_71(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_unique_ptr_int__std_default_delete_int__ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    return <CxxAllocator<std_unique_ptr_int__std_default_delete_int__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_72(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_unique_ptr_Shape__std_default_delete_Shape__ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    return <CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_73(
    self_: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<std_unique_ptr_int__std_default_delete_int__> {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>;
    return <CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__> > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_74(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_unique_ptr_int__std_default_delete_int__>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_75(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std_unique_ptr_Shape__std_default_delete_Shape__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_76(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>>,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<CxxVector<std_unique_ptr_int__std_default_delete_int__>>() as u64,
    ) as usize;
}
pub unsafe fn allocator_construct_77(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        let __p: *mut std_unique_ptr_int__std_default_delete_int__ =
            (object as *mut ::libc::c_void).cast();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_78(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut object: *mut std_unique_ptr_Shape__std_default_delete_Shape__,
    args: RvalueRef<std_unique_ptr_Shape__std_default_delete_Shape__>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    let args = args.as_ptr() as *mut std_unique_ptr_Shape__std_default_delete_Shape__;
    {
        let __p: *mut std_unique_ptr_Shape__std_default_delete_Shape__ =
            (object as *mut ::libc::c_void).cast();
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_79(
    _a0: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: *mut CxxVector<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>;
    {
        let __p: *mut CxxVector<std_unique_ptr_int__std_default_delete_int__> =
            (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ());
        __p
    };
}
pub unsafe fn allocator_construct_80(
    _a0: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: *mut CxxVector<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<CxxVector<std_unique_ptr_int__std_default_delete_int__>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>;
    let args = args.as_ptr() as *mut CxxVector<std_unique_ptr_int__std_default_delete_int__>;
    {
        let __p: *mut CxxVector<std_unique_ptr_int__std_default_delete_int__> =
            (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_81(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: *mut std_unique_ptr_int__std_default_delete_int__,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*object),
    ));
}
pub unsafe fn allocator_destroy_82(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>>,
    mut object: *mut std_unique_ptr_Shape__std_default_delete_Shape__,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_Shape__std_default_delete_Shape__>;
    <std_unique_ptr_Shape__std_default_delete_Shape__ as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*object),
    ));
}
pub unsafe fn allocator_destroy_83(
    _a0: LvalueRef<CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>>,
    mut object: *mut CxxVector<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<CxxVector<std_unique_ptr_int__std_default_delete_int__>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn pair_construct_26(
    __return: *mut (
        Vec<libc::c_char>,
        std_unique_ptr_int__std_default_delete_int__,
    ),
    first: *const [libc::c_char; 2],
    second: RvalueRef<*mut ::libc::c_void>,
) {
    let second = second.as_ptr() as *mut *mut ::libc::c_void;
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_96 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_96,
                (0..).take_while(|&i| *(__tmp_96).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        std_unique_ptr_int__std_default_delete_int__::constructor_2_3(
            &raw mut (*__return).1,
            std::ptr::null_mut::<::libc::c_void>(),
        );
    };
    return;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<*mut Sq>,), OrphanRuleMarker>
    for std_unique_ptr_Shape__std_default_delete_Shape__
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<*mut Sq>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut *mut Sq;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_unique_ptr_Shape__std_default_delete_Shape__::constructor_3_1(
                __p,
                base_ptr!(*args, __base) as *mut Shape,
            );
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_unique_ptr_int__std_default_delete_int__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Shape__std_default_delete_Shape__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_Shape__std_default_delete_Shape__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std___cpp2rust_key_of_map_std_basic_string_char___std_unique_ptr_int__std_default_delete_int_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_unique_ptr_int__std_default_delete_int______true_::copy_assign is never defined") } }
impl CopyAssignable for std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::copy_assign is never defined") } }
impl MoveAssignable for std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_deque_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::move_assign is never defined") } }
impl CopyAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::move_assign is never defined") } }
impl MoveAssignable for std_optional_std_unique_ptr_int__std_default_delete_int___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_unique_ptr_int__std_default_delete_int___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_Rect__std_default_delete_Rect__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Rect__std_default_delete_Rect__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const trivial__44);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_45);
}
