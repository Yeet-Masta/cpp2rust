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
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , ) { (&raw mut (*this).base_).write(base ); } pub unsafe fn base ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  ; return ( * this ) . base_ ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( * this ) . base_ ;
;
;
std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut position ) , ) ;
{ return   (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32)     ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ > { let this =  this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  ; std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_dec_8 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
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
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { pub unsafe fn constructor_2(this: *mut Self, mut base: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , ) { (&raw mut (*this).base_).write(base ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ = ( * this ) . base_ ;
;
;
std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_dec_8 ( LvalueRef::bind(&raw mut position ) , ) ;
{ return   (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const (Vec<libc::c_char>, i32)     ;
} panic!("ub: non-void function does not return a value") } }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ >>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  ;
    let b =  b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  ;
    return {
        temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_1 = std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_ne_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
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
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: LvalueRef<Const<(i32, libc::c_char)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *const (i32, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: LvalueRef<(i32, libc::c_char)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: RvalueRef<(i32, libc::c_char)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: RvalueRef<(i32, libc::c_char)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_4(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args: LvalueRef<(i32, libc::c_char)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, libc::c_char);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_1_5(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<libc::c_char>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    let args_3 = args_3.as_ptr() as *mut libc::c_char;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_6(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
                RvalueRef::bind(args_3),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = Box::leak(
                Box::new(<std___cpp2rust_tree_node_std_pair_const_int__char__>::zero_init()),
            );
            std___cpp2rust_tree_node_std_pair_const_int__char__::constructor_2_7(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_2_2(
                __p,
                *args_1,
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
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
pub unsafe fn __cpp2rust_copied_14(
    __return: *mut CxxAllocator<(i32, libc::c_char)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    other: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_22(
    allocator: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_23(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_swap_allocators_24(
    a: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    b: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
) {
    let a = a.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    let b = b.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__char_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__char_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, libc::c_char)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, libc::c_char);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__char__,
    pub __allocator_: *mut CxxAllocator<(i32, libc::c_char)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, libc::c_char)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, libc::c_char)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__char___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__char____std_pair_const_int__char___std_allocator_std_pair_const_int__char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
pub unsafe fn __cpp2rust_equal_25(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let mut i : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_19 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_19 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &i;
            temporary!(__tmp_2 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_3 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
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
            temporary!(__tmp_4 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_27(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_5 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_eq_27(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })
    };
}
pub unsafe fn __cpp2rust_less_28(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let mut i : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_19 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ;
    let mut j : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_19 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) ;
    'loop_: while {
        temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &i;
            temporary!(__tmp_6 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_7 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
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
            temporary!(__tmp_8 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) );
            operator_eq_27(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        }) && ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = &j;
            temporary!(__tmp_9 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) );
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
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
        let args = args.as_ptr() as *const (i32, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, libc::c_char)>) {
        let args = args.as_ptr() as *mut (i32, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, libc::c_char)>) {
        let args = args.as_ptr() as *mut (i32, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_4(this: *mut Self, args: RvalueRef<(i32, libc::c_char)>) {
        let args = args.as_ptr() as *mut (i32, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_1_5(this: *mut Self, args: LvalueRef<(i32, libc::c_char)>) {
        let args = args.as_ptr() as *mut (i32, libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_2_6(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<libc::c_char>,
    ) {
        let key = key.as_ptr() as *mut i32;
        let args = args.as_ptr() as *mut libc::c_char;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(*args);
        };
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__char__ {
    pub unsafe fn constructor_2_7(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
    ) {
        let key = key.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0 as libc::c_char);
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<Vec<libc::c_char>>,
    ) {
        let key = key.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace(&mut (*key), vec![0]));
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
pub unsafe fn __cpp2rust_tree_next_30(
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
pub unsafe fn __cpp2rust_tree_previous_31(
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
pub unsafe fn __cpp2rust_tree_replace_32(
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
pub unsafe fn __cpp2rust_tree_rotate_left_33(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_32(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_34(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_32(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_35(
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
                __cpp2rust_tree_rotate_left_33(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_34(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_34(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_33(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_36(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_37(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if (link) == ((*header).left) {
        (*header).left = if ((*header).left) == ((*header).right) {
            header
        } else {
            __cpp2rust_tree_next_30(link)
        };
        if ((*header).left) == (header) {
            (*header).right = header;
        }
    } else if (link) == ((*header).right) {
        (*header).right = __cpp2rust_tree_previous_31(link);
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
        __cpp2rust_tree_replace_32(header, link, child);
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
            __cpp2rust_tree_replace_32(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_32(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_36((child).cast_const()))
    {
        if (child) == ((*parent).left) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_33(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_36(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_36(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_36(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_34(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_33(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_34(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_36(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_36(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_36(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_33(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_34(header, parent);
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
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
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
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__char__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__))
            .value as *mut (i32, libc::c_char);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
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
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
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
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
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
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
        return (&raw mut (*(derived_ptr!(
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
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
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
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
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
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
            .value as *mut (Vec<libc::c_char>, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_30((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).__link_ = __cpp2rust_tree_previous_31((*this).__link_);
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
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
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
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  ;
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
        let this = this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_;
        (*this).__link_ = __cpp2rust_tree_previous_31((*this).__link_);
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
pub unsafe fn operator_eq_27(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_26(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_43_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__char___false__0 ( LvalueRef::bind(this ) , first , last , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, libc::c_char)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(i32, libc::c_char)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (i32, libc::c_char)  = (  * values   ).begin() ; let _last: *const (i32, libc::c_char)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_43_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn operator_assign_17 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<(i32, libc::c_char)> > , ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ > { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>  ; let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (i32, libc::c_char)  = (  * values   ).begin() ; let _last: *const (i32, libc::c_char)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_43_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return   ( ( * this ) . size_ ) == ( 0_usize )   ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return ( * this ) . size_ ;
} pub unsafe fn key_comp ( this: LvalueRef<Const<Self>> , ) -> std_less_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; return ( * this ) . compare_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . compare_ ).bind_lvalue(), (& mut ( * other ) . compare_ ).bind_lvalue()) ;
  { let _a: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _b: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * other ) . allocator_ ; __cpp2rust_swap_allocators_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: LvalueRef<Const<(i32, libc::c_char) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *const (i32, libc::c_char)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_const_struct_std_pair_const_int__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: RvalueRef<(i32, libc::c_char) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *mut (i32, libc::c_char)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std_pair_const_int__char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , value: LvalueRef<Const<(i32, libc::c_char) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *const (i32, libc::c_char)  ; { return { temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_10, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_10 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_41 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , value: RvalueRef<(i32, libc::c_char) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *mut (i32, libc::c_char)  ; { return { temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_11, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_38 ( LvalueRef::bind(this ) , &raw mut __tmp_11 , RvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_44 ( this: LvalueRef<Self> , values : ParameterObject<CxxInitializerList<(i32, libc::c_char)> > , ) { let values =  values.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>  ; let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ;   { let _first: *const (i32, libc::c_char)  = (  * values   ).begin() ; let _last: *const (i32, libc::c_char)  = (  * values   ).end() ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_43_const_struct_std_pair_const_int__char__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_30 ( position . __link_ , ) ;
;
;
  { let __object = ( this ) .cast_const() ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__delete ( LvalueRef::bind(__object) , _node , ) }   ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; if { temporary!(__tmp_12: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());(   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = & first ; temporary!(__tmp_12 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) }   ) && (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = & last ; temporary!(__tmp_13 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) }   ) } { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = & first ; operator_ne_26 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { { temporary!(__tmp_15: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());temporary!(__tmp_14: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_14, std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __tmp_14, LvalueRef::bind(temporary!(__tmp_15 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::erase_47 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__find_83_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; return std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__count_84_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_61 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__lower_bound_81_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_62 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__upper_bound_82_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_63 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__upper_bound_82_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_64 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, std___cpp2rust_tree_iterator_std_pair_const_int__char___false_) , key: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , )  ,  std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::upper_bound_62 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , )  ) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; __cpp2rust_tree_erase_37 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; if   { let _a: *const CxxAllocator<(i32, libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_16: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = & position ; temporary!(__tmp_16 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) }   } { 'for_body: { { temporary!(__tmp_17: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_17 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std_pair_const_int__char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, libc::c_char) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__char__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_31 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_35 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__char_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__char__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; { return { temporary!(__tmp_18: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_18, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_18 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__char__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_const_struct_std_pair_const_int__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__char__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__char__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_39_struct_std_pair_const_int__char__ref_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: LvalueRef<(i32, libc::c_char) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *mut (i32, libc::c_char)  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std_pair_const_int__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn insert_39_struct_std_pair_int__char__0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) , value: RvalueRef<(i32, libc::c_char) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *mut (i32, libc::c_char)  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std_pair_int__char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn insert_42_struct_std_pair_const_int__char__ref_0 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ , value: LvalueRef<(i32, libc::c_char) >, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let value =  value.as_ptr() as *mut (i32, libc::c_char)  ; return   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std_pair_const_int__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__insert_hint ( LvalueRef::bind(__object) , hint , _node , ) }   ;
} pub unsafe fn insert_43_class_std___cpp2rust_tree_iterator_struct_std_pair_const_int__char___false__0 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , mut last : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; 'loop_: while   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_  = & first ; operator_ne_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { { { temporary!(__tmp_19: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_19 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_42_struct_std_pair_const_int__char__ref_0 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut (i32, libc::c_char) ) ) ) , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} } pub unsafe fn insert_43_class___gnu_cxx___normal_iterator_struct_std_pair_int__char__ptr__class_std_vector_struct_std_pair_int__char______0 ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<(i32, libc::c_char)> > , last : ParameterObject<RandomAccessIterator<(i32, libc::c_char)> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<(i32, libc::c_char)>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<(i32, libc::c_char)>  ; let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; 'loop_: while NotEqualComparable::is_not_equal((first ).bind_lvalue_const(), (last ).bind_lvalue_const()) { { { temporary!(__tmp_20: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_20 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std_pair_int__char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut (i32, libc::c_char) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} } pub unsafe fn insert_43_const_struct_std_pair_const_int__char__ptr_0 ( this: LvalueRef<Self> , mut first : *const (i32, libc::c_char) , mut last : *const (i32, libc::c_char) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_21: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_21 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_int__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, libc::c_char) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args =  args.as_ptr() as *const (i32, libc::c_char)  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, libc::c_char) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args =  args.as_ptr() as *mut (i32, libc::c_char)  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, libc::c_char) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args =  args.as_ptr() as *mut (i32, libc::c_char)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_int__char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, libc::c_char) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args =  args.as_ptr() as *mut (i32, libc::c_char)  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_int__char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, libc::c_char) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args =  args.as_ptr() as *mut (i32, libc::c_char)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int_char ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<libc::c_char >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; let args_2 =  args_2.as_ptr() as *mut libc::c_char  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , RvalueRef ::bind ( args_2 ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut i32  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__lower_bound_81_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { ( * this ) . header_ } else { bound } ;
} unsafe fn __count_84_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let key =  key.as_ptr() as *const i32  ; let mut last : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__upper_bound_82_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__lower_bound_81_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
'loop_: while   ( link ) != ( last )   { 'for_body: { count .prefix_inc() ;
} link = __cpp2rust_tree_next_30 ( link , ) ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, libc::c_char)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, libc::c_char)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, libc::c_char)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (Vec<libc::c_char>, i32)  = (  * values   ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (  * values   ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn rbegin_24 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn crbegin ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_22 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn rend_27 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; { return { temporary!(__tmp_22: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_22, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_22 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_23: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_23 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_23 ) , ) }   } { 'for_body: { { temporary!(__tmp_24: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_24 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_31 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_35 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { return { temporary!(__tmp_25: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_25, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_25 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_26: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_26 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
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
pub struct std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ , }
impl std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let other = other.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::swap ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( & mut ( * other ) . __base ) , ) ;
    }
    pub unsafe fn operator_index_5(
        this: LvalueRef<Self>,
        key: RvalueRef<i32>,
    ) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        return LvalueRef::bind({
            temporary!(__tmp_27: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
            & mut (  * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_27, std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_27 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1
        });
    }
    pub unsafe fn at_6(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *const i32;
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_28: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ =
                    &position;
                temporary!(__tmp_28 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_28))
            }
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
        let _a0 = _a0.as_ptr()
            as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<(i32, libc::c_char)>>,
    ) {
        let __a0 = __a0.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>;
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
    pub unsafe fn constructor_8_1(
        this: *mut Self,
        mut __a0: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
        mut __a1: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    ) {
        std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::constructor_4_1(&raw mut (*this).__base, __a0 , __a1 ) ;
    }
    pub unsafe fn emplace_8_int_char_0(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<libc::c_char>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        let value = value.as_ptr() as *mut libc::c_char;
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::__try_emplace_18_int_char ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_11_char(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<libc::c_char>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        let args = args.as_ptr() as *mut libc::c_char;
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::__try_emplace_18_int_char ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) ;
        return;
    }
    pub unsafe fn try_emplace_11(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::__try_emplace_18_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
        return;
    }
    pub unsafe fn insert_or_assign_13_char(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        value: RvalueRef<libc::c_char>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        let value = value.as_ptr() as *mut libc::c_char;
        let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if {
            temporary!(__tmp_29: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ =
                    &position;
                temporary!(__tmp_29 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) );
                operator_ne_40(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_29))
            }
        } {
            (*std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
                LvalueRef::bind(&raw const position),
            ))
            .1 = *value;
            __return.write((position, false));
            return;
        }
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::emplace_8_int_char_0 ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , RvalueRef ::bind ( value ) , ) ;
        return;
    }
    unsafe fn __try_emplace_18_int_char(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
        args: RvalueRef<libc::c_char>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        let args = args.as_ptr() as *mut libc::c_char;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_30: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  =   { temporary!(__tmp_30 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std___cpp2rust_mapped_int_char ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_30 ) , RvalueRef ::bind ( key ) , RvalueRef ::bind ( args ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
        return;
    }
    unsafe fn __try_emplace_18_int(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            bool,
        ),
        key: RvalueRef<i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
        let key = key.as_ptr() as *mut i32;
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_31: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__char__  =   { temporary!(__tmp_31 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__new_77_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_31 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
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
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_32: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_32, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_32 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_33: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  =   { temporary!(__tmp_33 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_33 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
pub unsafe fn operator_eq_41(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    return (   ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::size ( LvalueRef::bind(&raw const ( * a ) . __base ) , ) ) == ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::size ( LvalueRef::bind(&raw const ( * b ) . __base ) , ) )   ) && ( __cpp2rust_equal_25 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
pub unsafe fn operator_ne_42(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    return !({
        let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ =
            a;
        operator_eq_41(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_43(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    return __cpp2rust_less_28(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_gt_44(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    return __cpp2rust_less_28(LvalueRef::bind(b), LvalueRef::bind(a));
}
pub unsafe fn operator_le_45(
    a: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
    b: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let b = b.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    return !(__cpp2rust_less_28(LvalueRef::bind(b), LvalueRef::bind(a)));
}
pub unsafe fn text_46(
    __return: *mut Vec<libc::c_char>,
    m: LvalueRef<
        Const<std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___>,
    >,
) {
    let m = m.as_ptr()
        as *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___;
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_19 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * m ) . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ =
                &__begin1;
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let entry : *const (i32, libc::c_char) = & ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *const (i32, libc::c_char) ) ) ;
                {
                    (out).append_chars(&[
                        ((('0' as libc::c_char) as i32) + ((*entry).0)) as libc::c_char
                    ]);
                };
                {
                    (out).append_chars(&[(*entry).1]);
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
pub unsafe fn construct_47() {
    object!(
        list,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        |list| {
            temporary!(__tmp_35: [ (i32, libc::c_char) ; 4] = ZeroInitialization::zero_init());
            temporary!(__tmp_34: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_11(list, ParameterObject::bind(temporary!(__tmp_34 = CxxInitializerList::new(  temporary!(__tmp_35 = [ ( 3  ,    'c' as libc::c_char    ) , ( 1  ,    'a' as libc::c_char    ) , ( 2  ,    'b' as libc::c_char    ) , ( 1  ,    'z' as libc::c_char    ) , ] )  as *const (i32, libc::c_char)   , 4) )) )
        }
    );
    {
        temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (*temporary!(
                __tmp_36,
                text_46(&raw mut __tmp_36, LvalueRef::bind(&list),)
            )) == {
                std::slice::from_raw_parts(
                    c"1a2b3c".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"1a2b3c".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }
        )
    };
    object!(
        range,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        |range| {
            temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_8_1(range, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(&raw mut list . __base ) , ) ,   { temporary!(__tmp_37 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::find_56 ( LvalueRef::bind(&raw mut list . __base ) , LvalueRef ::bind ( & mut __tmp_37 ) , ) }   )
        }
    );
    {
        temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (*temporary!(
                __tmp_38,
                text_46(&raw mut __tmp_38, LvalueRef::bind(&range),)
            )) == {
                std::slice::from_raw_parts(
                    c"1a2b".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"1a2b".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }
        )
    };
    {
        temporary!(__tmp_40: [ (i32, libc::c_char) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_39: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_39 = CxxInitializerList::new(
                    temporary!(__tmp_40 = [(4, 'd' as libc::c_char),])
                        as *const (i32, libc::c_char),
                    1
                )
            );
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_ :: operator_assign_17 ( LvalueRef::bind(&raw mut range . __base ) , ParameterObject::bind(& mut __tmp_39) , )
        }
    };
    {
        temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (*temporary!(
                __tmp_41,
                text_46(&raw mut __tmp_41, LvalueRef::bind(&range),)
            )) == {
                std::slice::from_raw_parts(
                    c"4d".as_ptr(),
                    (0..).take_while(|&i| *(c"4d".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        )
    };
}
pub unsafe fn insert_48() {
    object!(
        m,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_1(
        )
    );
    assert!( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::empty ( LvalueRef::bind(&raw const m . __base ) , )  );
    let mut value: (i32, libc::c_char) = (1, 'a' as libc::c_char);
    {
        temporary!(__tmp_42: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_44: (i32, libc::c_char) = ZeroInitialization::zero_init());
        temporary!(__tmp_43: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        assert!( ( ( *temporary!(__tmp_42, std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_39_struct_std_pair_const_int__char__ref_0 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_42 , LvalueRef ::bind ( & mut value ) , ) )   ).1 ) && ( ! ( ( *temporary!(__tmp_43,   { temporary!(__tmp_44 = ( 1  ,    'b' as libc::c_char    ) ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_38 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __tmp_43 , RvalueRef ::bind ( & mut __tmp_44 ) , ) }   )   ).1 ) )  )
    };
    {
        temporary!(__tmp_45: (i32, libc::c_char) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                let __object = &raw mut m.__base;
                temporary!(__tmp_45 = (5, 'e' as libc::c_char));
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_39_struct_std_pair_int__char__0 ( LvalueRef::bind(__object) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_45 ) , )
            };
        }
    };
    {
        temporary!(__tmp_47: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: (i32, libc::c_char) = ZeroInitialization::zero_init());
        temporary!(__tmp_46: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!(   ( (  * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_46 =   { let __object = &raw mut m . __base ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_47 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; temporary!(__tmp_48 = ( 7  ,    'g' as libc::c_char    ) ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_41 ( LvalueRef::bind(__object) , _hint , RvalueRef ::bind ( & mut __tmp_48 ) , ) }   ) ) ) ) , )   ).0 ) == ( 7 )    )
    };
    object!(more, CxxVector<(i32, libc::c_char)>, |more| {
        Constructor::construct(
            more,
            ((&mut (CxxInitializerList::new(
                &mut ([(2, 'b' as libc::c_char), (5, 'z' as libc::c_char)])
                    as *const (i32, libc::c_char),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_49: RandomAccessIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        {
            let __object = &raw mut m.__base;
            temporary!(__tmp_49 = (more).begin());
            temporary!(__tmp_50 = (more).end());
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_43_class___gnu_cxx___normal_iterator_struct_std_pair_int__char__ptr__class_std_vector_struct_std_pair_int__char______0 ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_49) , ParameterObject::bind(& mut __tmp_50) , )
        }
    };
    {
        temporary!(__tmp_52: [ (i32, libc::c_char) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_51: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_51 = CxxInitializerList::new(
                    temporary!(__tmp_52 = [(3, 'c' as libc::c_char), (4, 'd' as libc::c_char),])
                        as *const (i32, libc::c_char),
                    2
                )
            );
            std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::insert_44 ( LvalueRef::bind(&raw mut m . __base ) , ParameterObject::bind(& mut __tmp_51) , )
        }
    };
    {
        temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (*temporary!(__tmp_53, text_46(&raw mut __tmp_53, LvalueRef::bind(&m),))) == {
                std::slice::from_raw_parts(
                    c"1a2b3c4d5e7g".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"1a2b3c4d5e7g".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }
        )
    };
    {
        temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_56: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_54: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
        assert!( ( ! ( ( *temporary!(__tmp_54,   { temporary!(__tmp_55 = 1 ); temporary!(__tmp_56 =   'A' as libc::c_char   ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::insert_or_assign_13_char ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_54 , RvalueRef ::bind ( & mut __tmp_55 ) , RvalueRef ::bind ( & mut __tmp_56 ) , ) }   )   ).1 ) ) && (   (   ( * ((  { temporary!(__tmp_57 = 1 ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::at_6 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_57 ) , ) }   ).as_ptr() as *mut libc::c_char ) ) as i32   ) == (   ( 'A' as libc::c_char ) as i32   )   )  )
    };
    {
        temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_60: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_58: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_62: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_63: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_61: (std___cpp2rust_tree_iterator_std_pair_const_int__char___false_, bool) = ZeroInitialization::zero_init());
        assert!( ( ( *temporary!(__tmp_58,   { temporary!(__tmp_59 = 6 ); temporary!(__tmp_60 =   'f' as libc::c_char   ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::insert_or_assign_13_char ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_58 , RvalueRef ::bind ( & mut __tmp_59 ) , RvalueRef ::bind ( & mut __tmp_60 ) , ) }   )   ).1 ) && ( ! ( ( *temporary!(__tmp_61,   { temporary!(__tmp_62 = 6 ); temporary!(__tmp_63 =   'x' as libc::c_char   ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::try_emplace_11_char ( LvalueRef::bind(&raw mut m ) , &raw mut __tmp_61 , RvalueRef ::bind ( & mut __tmp_62 ) , RvalueRef ::bind ( & mut __tmp_63 ) , ) }   )   ).1 ) )  )
    };
}
pub unsafe fn lookup_49() {
    object!(
        m,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        |m| {
            temporary!(__tmp_65: [ (i32, libc::c_char) ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_64: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_64 = CxxInitializerList::new(  temporary!(__tmp_65 = [ ( 1  ,    'a' as libc::c_char    ) , ( 3  ,    'c' as libc::c_char    ) , ( 5  ,    'e' as libc::c_char    ) , ] )  as *const (i32, libc::c_char)   , 3) )) )
        }
    );
    let constant : *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ = & m ;
    {
        temporary!(__tmp_66: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_67: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_66 = 3);
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::count ( LvalueRef::bind(&raw const m . __base ) , LvalueRef ::bind ( & mut __tmp_66 ) , )
            }) == (1_usize))
                && (({
                    temporary!(__tmp_67 = 4);
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::count ( LvalueRef::bind(&raw const m . __base ) , LvalueRef ::bind ( & mut __tmp_67 ) , )
                }) == (0_usize))
        )
    };
    {
        temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_68: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_71: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_70: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!( (   ( (  * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_68 =   { temporary!(__tmp_69 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_60 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_69 ) , ) }   ) ) ) ) , )   ).0 ) == ( 3 )   ) && (   ( (  * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_70 =   { temporary!(__tmp_71 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::upper_bound_62 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_71 ) , ) }   ) ) ) ) , )   ).0 ) == ( 5 )   )  )
    };
    {
        temporary!(__tmp_73: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        assert!(   ( (  * std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_72 =   { temporary!(__tmp_73 = 4 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::lower_bound_61 ( LvalueRef::bind(&raw const ( * constant ) . __base ) , LvalueRef ::bind ( & mut __tmp_73 ) , ) }   ) ) ) ) , )   ).0 ) == ( 5 )    )
    };
    {
        temporary!(__tmp_75: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_74: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ = ZeroInitialization::zero_init());
        assert!({
            temporary!(
                __tmp_74 = {
                    temporary!(__tmp_75 = 5);
                    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::upper_bound_63 ( LvalueRef::bind(&raw const ( * constant ) . __base ) , LvalueRef ::bind ( & mut __tmp_75 ) , )
                }
            );
            temporary!(__tmp_76 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_22 ( LvalueRef::bind(&raw const ( * constant ) . __base ) , ) );
            operator_eq_27(
                LvalueRef::bind(&mut __tmp_74),
                LvalueRef::bind(&mut __tmp_76),
            )
        })
    };
    object!(
        range,
        (
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
            std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
        ),
        |range| {
            temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_77 = 3);
                std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::equal_range_64 ( LvalueRef::bind(&raw mut m . __base ) , range , LvalueRef ::bind ( & mut __tmp_77 ) , )
            }
        }
    );
    assert!(
        ({
            let _first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = (range).0;
            let _last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = (range).1;
            distance_50(_first, _last)
        }) == (1_isize)
    );
    (*std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_arrow(
        LvalueRef::bind(&raw const (range).0),
    ))
    .1 = 'C' as libc::c_char;
    {
        temporary!(__tmp_78: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_79: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_80: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_81: i32 = ZeroInitialization::zero_init());
        assert!( (   (   ( * ((  { temporary!(__tmp_78 = 3 ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_78 ) , ) }   ).as_ptr() as *mut libc::c_char ) ) as i32   ) == (   ( 'C' as libc::c_char ) as i32   )   ) && (   { let __object = & ( * (temporary!(__tmp_79 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::key_comp ( LvalueRef::bind(&raw const m . __base ) , ) ) ) ) ; temporary!(__tmp_80 = 1 ); temporary!(__tmp_81 = 2 ); std_less_int_ :: operator_call ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_80 ) , LvalueRef ::bind ( & mut __tmp_81 ) , ) }   )  )
    };
}
pub unsafe fn erase_51() {
    object!(
        m,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        |m| {
            temporary!(__tmp_83: [ (i32, libc::c_char) ; 4] = ZeroInitialization::zero_init());
            temporary!(__tmp_82: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_82 = CxxInitializerList::new(  temporary!(__tmp_83 = [ ( 1  ,    'a' as libc::c_char    ) , ( 2  ,    'b' as libc::c_char    ) , ( 3  ,    'c' as libc::c_char    ) , ( 4  ,    'd' as libc::c_char    ) , ] )  as *const (i32, libc::c_char)   , 4) )) )
        }
    );
    {
        temporary!(__tmp_85: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_87: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_86: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_84: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_88: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!( (   ( (  * std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_84 =   { let __object = &raw mut m . __base ; let _first: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_85 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ) )) ;
__v } ; let _last: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_86 =   { temporary!(__tmp_87 = 3 ); std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::find_56 ( LvalueRef::bind(&raw mut m . __base ) , LvalueRef ::bind ( & mut __tmp_87 ) , ) }   ) )) ;
__v } ; std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::erase_48 ( LvalueRef::bind(__object) , _first , _last , ) }   ) ) ) ) , )   ).0 ) == ( 3 )   ) && ( ( *temporary!(__tmp_88, text_46 ( &raw mut __tmp_88 , LvalueRef ::bind ( & m ) , ) )   ) == { std::slice::from_raw_parts( c"3c4d" .as_ptr()  , (0..).take_while(|&i| *(c"3c4d" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } )  )
    };
    object!(
        other,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        |other| {
            temporary!(__tmp_90: [ (i32, libc::c_char) ; 1] = ZeroInitialization::zero_init());
            temporary!(__tmp_89: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_11(other, ParameterObject::bind(temporary!(__tmp_89 = CxxInitializerList::new(  temporary!(__tmp_90 = [ ( 9  ,    'i' as libc::c_char    ) , ] )  as *const (i32, libc::c_char)   , 1) )) )
        }
    );
    std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::swap(
        LvalueRef::bind(&raw mut m),
        LvalueRef::bind(&mut other),
    );
    {
        temporary!(__tmp_91: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_92: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_91, text_46(&raw mut __tmp_91, LvalueRef::bind(&m),))) == {
                std::slice::from_raw_parts(
                    c"9i".as_ptr(),
                    (0..).take_while(|&i| *(c"9i".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) && ((*temporary!(
                __tmp_92,
                text_46(&raw mut __tmp_92, LvalueRef::bind(&other),)
            )) == {
                std::slice::from_raw_parts(
                    c"3c4d".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"3c4d".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::clear ( LvalueRef::bind(&raw mut m . __base ) , ) ;
    {
        temporary!(__tmp_93: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_94: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = ZeroInitialization::zero_init());
        assert!( ( std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::empty ( LvalueRef::bind(&raw const m . __base ) , ) ) && (   { temporary!(__tmp_93 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ); temporary!(__tmp_94 = std___cpp2rust_tree_int__std_pair_const_int__char___std___cpp2rust_key_of_map_int__char___std_less_int___std_allocator_std_pair_const_int__char____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ); operator_eq_38 ( LvalueRef ::bind ( & mut __tmp_93 ) , LvalueRef ::bind ( & mut __tmp_94 ) , ) }   )  )
    };
}
pub unsafe fn compare_52() {
    object!(
        a,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___,
        |a| {
            temporary!(__tmp_96: [ (i32, libc::c_char) ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_95: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_11(a, ParameterObject::bind(temporary!(__tmp_95 = CxxInitializerList::new(  temporary!(__tmp_96 = [ ( 1  ,    'a' as libc::c_char    ) , ( 2  ,    'b' as libc::c_char    ) , ] )  as *const (i32, libc::c_char)   , 2) )) )
        }
    );
    object!(
        b,
        std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___::constructor_3(
            LvalueRef::bind(&a)
        )
    );
    assert!(
        ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_eq_41(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && (!({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_ne_42(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })) && ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_le_45(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })
    );
    {
        temporary!(__tmp_97: i32 = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_97 = 2 ); std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___ :: operator_index_5 ( LvalueRef::bind(&raw mut b ) , RvalueRef ::bind ( & mut __tmp_97 ) , ) }   ).as_ptr() as *mut libc::c_char ) ) =   'c' as libc::c_char
    };
    assert!(
        ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_ne_42(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & a ;
            operator_lt_43(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && ({
            let _a: *const std_map_int__char__std_less_int___std_allocator_std_pair_const_int__char___  = & b ;
            operator_gt_44(LvalueRef::bind(_a), LvalueRef::bind(&a))
        })
    );
}
pub unsafe fn reverse_53() {
    object!(m,  std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  , |m| { temporary!(__tmp_99: [ (Vec<libc::c_char>, i32) ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_98: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_11(m, ParameterObject::bind(temporary!(__tmp_98 = CxxInitializerList::new(  temporary!(__tmp_99 = [ ( std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  1  ) , ( std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  2  ) , ( std::slice::from_raw_parts( c"c" .as_ptr()  , (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  3  ) , ] )  as *const (Vec<libc::c_char>, i32)   , 3) )) )  });
    let mut keys: Vec<libc::c_char> = vec![0];
    let _dtor_keys = DestroyGuard::new(&raw mut keys);
    {
        let mut it : std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::rbegin_24 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while {
            temporary!(__tmp_100: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ = ZeroInitialization::zero_init());
            {
                let _a: *const std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__  = & it ;
                temporary!(__tmp_100 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::rend_27 ( LvalueRef::bind(&raw mut m . __base ) , ) );
                operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_100))
            }
        } {
            'for_body: {
                {
                    (keys ).append_chars(((  * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).0 ).chars());
                };
                (  * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 *= 2 ;
            }
            std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
        }
    }
    {
        temporary!(__tmp_101: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_102: std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ = ZeroInitialization::zero_init());
        assert!( ( (keys ) == { std::slice::from_raw_parts( c"cba" .as_ptr()  , (0..).take_while(|&i| *(c"cba" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && (   (   * ((  { temporary!(__tmp_101 = std::slice::from_raw_parts( c"c" .as_ptr()  , (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_101 ) , ) }   ).as_ptr() as *mut i32 )   ) == ( 6 )   ) && (   ( (  * std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_102 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::crbegin ( LvalueRef::bind(&raw const m . __base ) , ) ) ) ) ) , )   ).1 ) == ( 6 )   )  )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    construct_47();
    insert_48();
    lookup_49();
    erase_51();
    compare_52();
    reverse_53();
    return 0;
}
pub unsafe fn distance_between_54(
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while {
        let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ = &first;
        operator_ne_40(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_tree_iterator_std_pair_const_int__char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut first),
        );
    }
    return n;
}
pub unsafe fn distance_50(
    mut first: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
    mut last: std___cpp2rust_tree_iterator_std_pair_const_int__char___false_,
) -> isize {
    return distance_between_54(first, last, InputIteratorTag);
}
pub unsafe fn allocator_allocate_55(
    self_: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, libc::c_char) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    return <CxxAllocator<(i32, libc::c_char)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_max_size_56(
    _a0: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, libc::c_char)>() as u64) as usize;
}
pub unsafe fn allocator_construct_57(
    _a0: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    mut object: *mut (i32, libc::c_char),
    args: LvalueRef<Const<(i32, libc::c_char)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *const (i32, libc::c_char);
    {
        let __p: *mut (i32, libc::c_char) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_58(
    _a0: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    mut object: *mut (i32, libc::c_char),
    args: RvalueRef<(i32, libc::c_char)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
    let args = args.as_ptr() as *mut (i32, libc::c_char);
    {
        let __p: *mut (i32, libc::c_char) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_59(
    _a0: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
    mut object: *mut (i32, libc::c_char),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    type IndirectionResult = LvalueRef<(i32, libc::c_char)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, libc::c_char)> {
        let a = a.as_ptr() as *const Self;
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
        let a = a.as_ptr() as *mut Self;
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
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let a = a.as_ptr() as *const Self;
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
        let a = a.as_ptr() as *mut Self;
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
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_less_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, libc::c_char)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, libc::c_char)>> {
        let a = a.as_ptr() as *const Self;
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
        let a = a.as_ptr() as *mut Self;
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
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
