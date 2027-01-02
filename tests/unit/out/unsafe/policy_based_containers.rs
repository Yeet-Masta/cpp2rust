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
pub struct std_hash_int_ {
    __empty: EmptyObject,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_;
        return value as usize;
    }
}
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: EmptyObject,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) == (*b);
    }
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
pub struct std_greater_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_greater_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_greater_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_gt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_std_pair_long__int__ {
    __empty: EmptyObject,
}
impl std_greater_std_pair_long__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i64, i32)>>,
        b: LvalueRef<Const<(i64, i32)>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_greater_std_pair_long__int__;
        let a = a.as_ptr() as *const (i64, i32);
        let b = b.as_ptr() as *const (i64, i32);
        return LessThanComparable::is_less((b).bind_lvalue_const(), (a).bind_lvalue_const());
    }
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
pub struct std_less_std_pair_int__int__ {
    __empty: EmptyObject,
}
impl std_less_std_pair_int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<(i32, i32)>>,
        b: LvalueRef<Const<(i32, i32)>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_pair_int__int__;
        let a = a.as_ptr() as *const (i32, i32);
        let b = b.as_ptr() as *const (i32, i32);
        return LessThanComparable::is_less((a).bind_lvalue_const(), (b).bind_lvalue_const());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ {
    base_: __gnu_pbds_detail___tree_iterator_int__true_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: __gnu_pbds_detail___tree_iterator_int__true_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
    ) -> __gnu_pbds_detail___tree_iterator_int__true_ {
        let this = this.as_ptr()
            as *const std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__;
        let mut position: __gnu_pbds_detail___tree_iterator_int__true_ = (*this).base_;
        __gnu_pbds_detail___tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
            &raw mut position,
        ));
        return LvalueRef::bind(
            &(*((__gnu_pbds_detail___tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *const i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__> {
        let this = this.as_ptr()
            as *mut std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__;
        __gnu_pbds_detail___tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ {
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
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__;
        let mut position: std___cpp2rust_tree_iterator_int__true_ = (*this).base_;
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(&raw mut position));
        return LvalueRef::bind(
            &(*((std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *const i32)),
        );
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
        let this =
            this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__;
        let mut old: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ = *this;
        std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return old;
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
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    base_: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    base_: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_int__int___true__ {
    base_: __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_,
}
impl std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator___gnu_pbds_detail___tree_iterator_std_pair_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__>>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__>>,
) -> bool {
    let a = a.as_ptr() as *const std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__;
    let b = b.as_ptr() as *const std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__;
    return {
        temporary!(__tmp_0: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0 = std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            temporary!(
                __tmp_1 = std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
            operator_ne_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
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
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_hash_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_hash_node_int_>::zero_init()));
            std___cpp2rust_hash_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: LvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_hash_node_int_>::zero_init()));
            std___cpp2rust_hash_node_int_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_hash_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_hash_node_int_>::zero_init()));
            std___cpp2rust_hash_node_int_::constructor_1_3(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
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
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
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
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_hash_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_16(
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
pub unsafe fn __cpp2rust_copied_17(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_19(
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
pub unsafe fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_22(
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
pub unsafe fn __cpp2rust_takes_memory_23(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i32);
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
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_11(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_hash_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_hash_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_hash_node_int_ = (*this).__node_;
                __cpp2rust_delete_14(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_hash_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { position : <std___cpp2rust_hash_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, i32),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, i32),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).code).write((*_a0).code);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_int_ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: i32,
}
pub unsafe fn __cpp2rust_next_bucket_count_31(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_32))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_33))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_33))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___true_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ =   * this   ;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_hash_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_hash_node_int_, __base)
                as *mut std___cpp2rust_hash_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_int__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_hash_iterator_int__true_;
        let mut old: std___cpp2rust_hash_iterator_int__true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_34(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_35(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_36(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_37(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_;
    let b = b.as_ptr()
        as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_int__true_ {
    pub __base: std___cpp2rust_hash_iterator_int__true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, i32)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_int_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i32)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_42 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , value: RvalueRef<(i32, i32) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let value =  value.as_ptr() as *mut (i32, i32)  ; { let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn erase_51 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut next : *mut std___cpp2rust_hash_link = ( * position . __link_ ) . next ;
;
;
  { let __object = ( this ) .cast_const() ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(__object) , _node , ) }   ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_52 ( this: LvalueRef<Self> , mut first : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , mut last : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = & first ; operator_ne_36 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { { temporary!(__tmp_3: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());temporary!(__tmp_2: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut first ).bind_lvalue(), (temporary!(__tmp_2, std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __tmp_2, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_51 ( LvalueRef::bind(this ) , first , ) ) )) )).bind_rvalue()).as_ptr() } ;
} return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_53 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut old_size : usize = ( * this ) . size_ ;
;
;
object!(range,  (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, std___cpp2rust_hash_iterator_std_pair_const_int__int___false_)  , |range| std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::equal_range_64 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
  { let __object = this ; let _first: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).0 )) ;
__v } ; let _last: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& (range ).1 )) ;
__v } ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_52 ( LvalueRef::bind(__object) , _first , _last , ) }   ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn find_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(  { let __object = ( this ) .cast_const() ; let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * key   , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} pub unsafe fn equal_range_64 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, std___cpp2rust_hash_iterator_std_pair_const_int__int___false_) , key: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut first : *mut std___cpp2rust_hash_link =  base_ptr!(  { let __object = ( this ) .cast_const() ; let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * key   , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ;
;
;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, first ) ;
__v }  ,  { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__after_equal_92_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , first , ) ) ;
__v }  ) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
let mut previous : *mut std___cpp2rust_hash_link =   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ;
;
;
'loop_: while   ( ( * previous ) . next ) != ( link )   { previous = ( * previous ) . next ;
} let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( next ) .cast_const() , ) } else { bucket } ;
;
;
if   ( next_bucket ) != ( bucket )   { ( * ( * this ) . buckets_ . offset ( ( next_bucket ) as isize ) ) = previous ;
} if (   ( previous ) == (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   )   ) && (   ( ( next ).is_null() ) || (   ( next_bucket ) != ( bucket )   )   ) { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = std::ptr::null_mut() ;
} ( * previous ) . next = next ;
( * link ) . next = std::ptr::null_mut() ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_35 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_31 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __after_equal_92_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : *mut std___cpp2rust_hash_link , ) -> *mut std___cpp2rust_hash_link { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; 'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { link = ( * link ) . next ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_basic_string_char__,
    equal_: std_equal_to_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__ >>, allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_std_basic_string_char__  ; let equal =  equal.as_ptr() as *const std_equal_to_std_basic_string_char__  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_42 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , value: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let value =  value.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; { let mut code : usize = StringHash::hash( &( * ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_5: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_5 = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_31 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut code : usize = StringHash::hash( &( * ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_91_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char___int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<i32> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_int_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<i32>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_17 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_int_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_91_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_int_  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_int__true_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_6: std___cpp2rust_hash_iterator_int__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_int__true_  = & position ; temporary!(__tmp_6 = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_int__true_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_int_  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_hash_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *const std___cpp2rust_hash_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *const std___cpp2rust_hash_node_int_ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let mut count : usize = __cpp2rust_next_bucket_count_31 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_int_ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_hash_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_int_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_91_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_int_ = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_77_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_hash_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_hash_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_int_ =  derived_ptr!(link , std___cpp2rust_hash_node_int_, __base) as *mut std___cpp2rust_hash_node_int_   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_32: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_33: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_7: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_8: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_9: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_7 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_8 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_9 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_10: std_hash_std_basic_string_char__ = ZeroInitialization::zero_init());temporary!(__tmp_11: std_equal_to_std_basic_string_char__ = ZeroInitialization::zero_init());temporary!(__tmp_12: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_10 = <std_hash_std_basic_string_char__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_11 = <std_equal_to_std_basic_string_char__ >::default() ) ), LvalueRef::bind(temporary!(__tmp_12 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  ; std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __gnu_pbds_null_type {
    __empty: EmptyObject,
}
pub static mut __is_set_39: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __gnu_pbds_detail___entry_int____gnu_pbds_null_type_ {
    __empty: EmptyObject,
}
impl __gnu_pbds_detail___entry_int____gnu_pbds_null_type_ {
    pub unsafe fn __key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
pub static mut __is_set_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __gnu_pbds_detail___entry_std_basic_string_char___int_ {
    __empty: EmptyObject,
}
impl __gnu_pbds_detail___entry_std_basic_string_char___int_ {
    pub unsafe fn __key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
        return LvalueRef::bind(&(*value).0);
    }
    pub unsafe fn __mapped(value: LvalueRef<(Vec<libc::c_char>, i32)>) -> LvalueRef<i32> {
        let value = value.as_ptr() as *mut (Vec<libc::c_char>, i32);
        return LvalueRef::bind(&mut (*value).1);
    }
    pub unsafe fn __make(
        __return: *mut (Vec<libc::c_char>, i32),
        key: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let key = key.as_ptr() as *const Vec<libc::c_char>;
        __return.write(((*key).clone(), 0_i32));
        return;
    }
}
pub static mut __is_set_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_ {
    __empty: EmptyObject,
}
impl __gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_ {
    pub unsafe fn __key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<(i32, i32)>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __gnu_pbds_detail___entry_int__int_ {
    __empty: EmptyObject,
}
impl __gnu_pbds_detail___entry_int__int_ {
    pub unsafe fn __mapped(value: LvalueRef<(i32, i32)>) -> LvalueRef<i32> {
        let value = value.as_ptr() as *mut (i32, i32);
        return LvalueRef::bind(&mut (*value).1);
    }
    pub unsafe fn __make(__return: *mut (i32, i32), key: LvalueRef<Const<i32>>) {
        let key = key.as_ptr() as *const i32;
        __return.write((*key, 0_i32));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ { pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ , }
impl std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            temporary!(__tmp_13: std_hash_int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_14: std_equal_to_int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_15: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_13 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_14 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_15 = CxxAllocator::zero_init() ) ))
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__;
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__;
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ { table_ : std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ , }
impl __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(&raw mut (*this).table_) ;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(&raw const ( * this ) . table_ . __base ) , ) ;
    }
    pub unsafe fn begin_9(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_ptr()
            as *mut __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * this ) . table_ . __base ) , ) ;
    }
    pub unsafe fn end_11(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_ptr()
            as *mut __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(&raw mut ( * this ) . table_ . __base ) , ) ;
    }
    pub unsafe fn find_13(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_ptr()
            as *mut __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        let key = key.as_ptr() as *const i32;
        return std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::find_60 ( LvalueRef::bind(&raw mut ( * this ) . table_ . __base ) , LvalueRef ::bind ( key ) , ) ;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr()
            as *mut __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        let key = key.as_ptr() as *const i32;
        return LvalueRef::bind({
            temporary!(__tmp_17: (i32, i32) = ZeroInitialization::zero_init());
            temporary!(__tmp_16: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            (__gnu_pbds_detail___entry_int__int_::__mapped ( LvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(& ( *temporary!(__tmp_16,   { let __object = &raw mut ( * this ) . table_ . __base ; temporary!(__tmp_17, __gnu_pbds_detail___entry_int__int_::__make ( &raw mut __tmp_17 , LvalueRef ::bind ( key ) , ) ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::insert_42 ( LvalueRef::bind(__object) , &raw mut __tmp_16 , RvalueRef ::bind ( & mut __tmp_17 ) , ) }   )   ).0 ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ).as_ptr() as *mut i32
        });
    }
    pub unsafe fn erase(this: LvalueRef<Self>, key: LvalueRef<Const<i32>>) -> bool {
        let this = this.as_ptr()
            as *mut __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        let key = key.as_ptr() as *const i32;
        return   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_53 ( LvalueRef::bind(&raw mut ( * this ) . table_ . __base ) , LvalueRef ::bind ( key ) , ) ) != ( 0_usize )   ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<
            Const<__gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).table_, LvalueRef::bind(& ( * _a0 ) . table_ )) ;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<__gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__;
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_4(&raw mut (*this).table_, RvalueRef::bind(& mut ( * _a0 ) . table_ )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ { table_ : std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_1(&raw mut (*this).table_) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___  ; return std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::size ( LvalueRef::bind(&raw const ( * this ) . table_ . __base ) , ) ;
} pub unsafe fn operator_index ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_19: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());temporary!(__tmp_18: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init()); (__gnu_pbds_detail___entry_std_basic_string_char___int_::__mapped ( LvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(& ( *temporary!(__tmp_18,   { let __object = &raw mut ( * this ) . table_ . __base ; temporary!(__tmp_19, __gnu_pbds_detail___entry_std_basic_string_char___int_::__make ( &raw mut __tmp_19 , LvalueRef ::bind ( key ) , ) ); std___cpp2rust_hash_table_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_42 ( LvalueRef::bind(__object) , &raw mut __tmp_18 , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   )   ).0 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ).as_ptr() as *mut i32   } ) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<__gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ >>, ) { let _a0 =  _a0.as_ptr() as *const __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___  ; std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).table_, LvalueRef::bind(& ( * _a0 ) . table_ )) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<__gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___  ; std_unordered_map_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_4(&raw mut (*this).table_, RvalueRef::bind(& mut ( * _a0 ) . table_ )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__
{
    table_: std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
}
impl __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_1(
            &raw mut (*this).table_,
        );
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__  ;
        return std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::size ( LvalueRef::bind(&raw const ( * this ) . table_ . __base ) , ) ;
    }
    pub unsafe fn insert(
        this: LvalueRef<Self>,
        __return: *mut (std___cpp2rust_hash_iterator_int__true_, bool),
        value: LvalueRef<Const<i32>>,
    ) {
        let this =  this.as_ptr() as *mut __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__  ;
        let value = value.as_ptr() as *const i32;
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::insert_41 ( LvalueRef::bind(&raw mut ( * this ) . table_ . __base ) , __return , LvalueRef ::bind ( value ) , ) ;
        return;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<__gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__ >>,
    ) {
        let _a0 =  _a0.as_ptr() as *const __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__  ;
        std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_3(
            &raw mut (*this).table_,
            LvalueRef::bind(&(*_a0).table_),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<__gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__  ;
        std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_4(
            &raw mut (*this).table_,
            RvalueRef::bind(&mut (*_a0).table_),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__
{
    pub __base: __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__,
}
impl __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<__gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >>, ) { let _a0 =  _a0.as_ptr() as *const __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__  ; __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::constructor_5(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<__gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__  ; __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::constructor_6(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__
{
    pub __base:
        __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__,
}
impl __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<__gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >>, ) { let _a0 =  _a0.as_ptr() as *const __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__  ; __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::constructor_5(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<__gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__  ; __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::constructor_6(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub __base : __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ , }
impl __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<__gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >>, ) { let _a0 =  _a0.as_ptr() as *const __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__  ; __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::constructor_5(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<__gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__  ; __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::constructor_6(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___tree_node_base {
    pub left: *mut __gnu_pbds_detail___tree_node_base,
    pub right: *mut __gnu_pbds_detail___tree_node_base,
    pub parent: *mut __gnu_pbds_detail___tree_node_base,
    pub size: usize,
    pub height: i32,
}
impl __gnu_pbds_detail___tree_node_base {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for __gnu_pbds_detail___tree_node_base {
    fn default() -> Self {
        unsafe {
            __gnu_pbds_detail___tree_node_base {
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                parent: std::ptr::null_mut(),
                size: 1_usize,
                height: 1,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___tree_node_int_ {
    pub __base: __gnu_pbds_detail___tree_node_base,
    pub value: i32,
}
impl __gnu_pbds_detail___tree_node_int_ {
    pub unsafe fn constructor_1(this: *mut Self, value: LvalueRef<Const<i32>>) {
        let value = value.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<__gnu_pbds_detail___tree_node_base>::default());
        (&raw mut (*this).value).write(*value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: __gnu_pbds_detail___tree_node_base,
    pub value: (Vec<libc::c_char>, i32),
}
impl __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, i32);
        (&raw mut (*this).__base).write(<__gnu_pbds_detail___tree_node_base>::default());
        Constructor::construct(&raw mut (*this).value, ((value).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct __gnu_pbds_detail___tree_node_std_pair_int__int__ {
    pub __base: __gnu_pbds_detail___tree_node_base,
    pub value: (i32, i32),
}
impl __gnu_pbds_detail___tree_node_std_pair_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self, value: LvalueRef<Const<(i32, i32)>>) {
        let value = value.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<__gnu_pbds_detail___tree_node_base>::default());
        Constructor::construct(&raw mut (*this).value, ((value).bind_lvalue_const(),));
    }
}
pub unsafe fn __size_of_43(mut node: *const __gnu_pbds_detail___tree_node_base) -> usize {
    return if !(node).is_null() {
        (*node).size
    } else {
        0_usize
    };
}
pub unsafe fn __height_of_44(mut node: *const __gnu_pbds_detail___tree_node_base) -> i32 {
    return if !(node).is_null() { (*node).height } else { 0 };
}
pub unsafe fn __next_45(
    mut node: *mut __gnu_pbds_detail___tree_node_base,
) -> *mut __gnu_pbds_detail___tree_node_base {
    if !((*node).right).is_null() {
        node = (*node).right;
        'loop_: while !((*node).left).is_null() {
            node = (*node).left;
        }
        return node;
    }
    'loop_: while (node) == ((*(*node).parent).right) {
        node = (*node).parent;
    }
    return (*node).parent;
}
pub unsafe fn __previous_46(
    mut node: *mut __gnu_pbds_detail___tree_node_base,
) -> *mut __gnu_pbds_detail___tree_node_base {
    if !((*node).left).is_null() {
        node = (*node).left;
        'loop_: while !((*node).right).is_null() {
            node = (*node).right;
        }
        return node;
    }
    'loop_: while (node) == ((*(*node).parent).left) {
        node = (*node).parent;
    }
    return (*node).parent;
}
pub unsafe fn __update_47(mut node: *mut __gnu_pbds_detail___tree_node_base) {
    let mut left: i32 = __height_of_44(((*node).left).cast_const());
    let mut right: i32 = __height_of_44(((*node).right).cast_const());
    (*node).height = (if (left) < (right) { right } else { left }) + (1);
    (*node).size = ((__size_of_43(((*node).left).cast_const()))
        .wrapping_add(__size_of_43(((*node).right).cast_const())))
    .wrapping_add(1_usize);
}
pub unsafe fn __replace_48(
    mut node: *mut __gnu_pbds_detail___tree_node_base,
    mut other: *mut __gnu_pbds_detail___tree_node_base,
) {
    let mut parent: *mut __gnu_pbds_detail___tree_node_base = (*node).parent;
    if ((*parent).left) == (node) {
        (*parent).left = other;
    } else {
        (*parent).right = other;
    }
    if !(other).is_null() {
        (*other).parent = parent;
    }
}
pub unsafe fn __rotate_left_49(
    mut node: *mut __gnu_pbds_detail___tree_node_base,
) -> *mut __gnu_pbds_detail___tree_node_base {
    let mut top: *mut __gnu_pbds_detail___tree_node_base = (*node).right;
    __replace_48(node, top);
    (*node).right = (*top).left;
    if !((*node).right).is_null() {
        (*(*node).right).parent = node;
    }
    (*top).left = node;
    (*node).parent = top;
    __update_47(node);
    __update_47(top);
    return top;
}
pub unsafe fn __rotate_right_50(
    mut node: *mut __gnu_pbds_detail___tree_node_base,
) -> *mut __gnu_pbds_detail___tree_node_base {
    let mut top: *mut __gnu_pbds_detail___tree_node_base = (*node).left;
    __replace_48(node, top);
    (*node).left = (*top).right;
    if !((*node).left).is_null() {
        (*(*node).left).parent = node;
    }
    (*top).right = node;
    (*node).parent = top;
    __update_47(node);
    __update_47(top);
    return top;
}
pub unsafe fn __rebalance_51(
    mut node: *mut __gnu_pbds_detail___tree_node_base,
    mut header: *mut __gnu_pbds_detail___tree_node_base,
) {
    'loop_: while (node) != (header) {
        'for_body: {
            __update_47(node);
            let mut balance: i32 = (__height_of_44(((*node).left).cast_const()))
                - (__height_of_44(((*node).right).cast_const()));
            if (balance) > (1) {
                if (__height_of_44(((*(*node).left).left).cast_const()))
                    < (__height_of_44(((*(*node).left).right).cast_const()))
                {
                    __rotate_left_49((*node).left);
                }
                node = __rotate_right_50(node);
            } else if (balance) < (-1_i32) {
                if (__height_of_44(((*(*node).right).right).cast_const()))
                    < (__height_of_44(((*(*node).right).left).cast_const()))
                {
                    __rotate_right_50((*node).right);
                }
                node = __rotate_left_49(node);
            }
        }
        node = (*node).parent;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___tree_iterator_int__true_ {
    node_: *mut __gnu_pbds_detail___tree_node_base,
}
impl __gnu_pbds_detail___tree_iterator_int__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut node: *mut __gnu_pbds_detail___tree_node_base,
    ) {
        (&raw mut (*this).node_).write(node);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).node_, __gnu_pbds_detail___tree_node_int_, __base)
                as *mut __gnu_pbds_detail___tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<__gnu_pbds_detail___tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut __gnu_pbds_detail___tree_iterator_int__true_;
        (*this).node_ = __next_45((*this).node_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> __gnu_pbds_detail___tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut __gnu_pbds_detail___tree_iterator_int__true_;
        let mut old: __gnu_pbds_detail___tree_iterator_int__true_ = *this;
        __gnu_pbds_detail___tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
            &raw mut (*this),
        ));
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<__gnu_pbds_detail___tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut __gnu_pbds_detail___tree_iterator_int__true_;
        (*this).node_ = __previous_46((*this).node_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __node(this: LvalueRef<Const<Self>>) -> *mut __gnu_pbds_detail___tree_node_base {
        let this = this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_int__true_;
        return (*this).node_;
    }
}
impl IteratorTraits for __gnu_pbds_detail___tree_iterator_int__true_ {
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
pub struct __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    node_: *mut __gnu_pbds_detail___tree_node_base,
}
impl __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut node: *mut __gnu_pbds_detail___tree_node_base,
    ) {
        (&raw mut (*this).node_).write(node);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Vec<libc::c_char>, i32)>> {
        let this =  this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  ;
        return LvalueRef ::bind ( & ( * (derived_ptr!(( * this ) . node_ , __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) ;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_,
    > {
        let this =  this.as_ptr() as *mut __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  ;
        (*this).node_ = __next_45((*this).node_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __node(this: LvalueRef<Const<Self>>) -> *mut __gnu_pbds_detail___tree_node_base {
        let this =  this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  ;
        return (*this).node_;
    }
}
impl IteratorTraits
    for __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    node_: *mut __gnu_pbds_detail___tree_node_base,
}
impl __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut node: *mut __gnu_pbds_detail___tree_node_base,
    ) {
        (&raw mut (*this).node_).write(node);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this =  this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . node_ , __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, i32) {
        let this =  this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return &mut (*(derived_ptr!(
            (*this).node_,
            __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        )
            as *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__))
            .value as *mut (Vec<libc::c_char>, i32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
    > {
        let this =  this.as_ptr() as *mut __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        (*this).node_ = __next_45((*this).node_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __node(this: LvalueRef<Const<Self>>) -> *mut __gnu_pbds_detail___tree_node_base {
        let this =  this.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
        return (*this).node_;
    }
}
impl IteratorTraits
    for __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ {
    node_: *mut __gnu_pbds_detail___tree_node_base,
}
impl __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut node: *mut __gnu_pbds_detail___tree_node_base,
    ) {
        (&raw mut (*this).node_).write(node);
    }
}
impl IteratorTraits for __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_52(
    a: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
    b: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const __gnu_pbds_detail___tree_iterator_int__true_;
    let b = b.as_ptr() as *const __gnu_pbds_detail___tree_iterator_int__true_;
    return (__gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind(
        &raw const (*a),
    ))) == (__gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub unsafe fn operator_eq_53(
    a: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
    b: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
) -> bool {
    let a =  a.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
    let b =  b.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
    return   ( __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind(&raw const ( * a ) ) , ) ) == ( __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind(&raw const ( * b ) ) , ) )   ;
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
    b: LvalueRef<Const<__gnu_pbds_detail___tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const __gnu_pbds_detail___tree_iterator_int__true_;
    let b = b.as_ptr() as *const __gnu_pbds_detail___tree_iterator_int__true_;
    return (__gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind(
        &raw const (*a),
    ))) != (__gnu_pbds_detail___tree_iterator_int__true_::__node(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub unsafe fn operator_ne_54(
    a: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
    b: LvalueRef<
        Const<
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_,
        >,
    >,
) -> bool {
    let a =  a.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
    let b =  b.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  ;
    return   ( __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind(&raw const ( * a ) ) , ) ) != ( __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::__node ( LvalueRef::bind(&raw const ( * b ) ) , ) )   ;
}
pub unsafe fn operator_ne_55(
    a: LvalueRef<
        Const<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
    b: LvalueRef<
        Const<__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  ;
    let b =  b.as_ptr() as *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  ;
    return   ( __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::__node ( LvalueRef::bind(&raw const ( * a ) ) , ) ) != ( __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::__node ( LvalueRef::bind(&raw const ( * b ) ) , ) )   ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__
{
    header_: *mut __gnu_pbds_detail___tree_node_base,
    compare_: std_less_int_,
}
impl __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return __size_of_43 ( ( ( * ( * this ) . header_ ) . left ) .cast_const() , ) ;
} pub unsafe fn begin_15 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::first ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ;
__v } ;
} pub unsafe fn end_17 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn rbegin_19 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__  = ZeroInitialization::zero_init(); std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::constructor_2(&raw mut __v, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn rend_21 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__  = ZeroInitialization::zero_init(); std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::constructor_2(&raw mut __v, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_25 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_27 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::upper ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn find_by_order_29 ( this: LvalueRef<Self> , mut order : usize , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::nth ( LvalueRef::bind(( this ) .cast_const() ) , order , ) ) ;
__v } ;
} pub unsafe fn order_of_key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; let mut order : usize = 0_usize ;
;
;
let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { order = ( order ) . wrapping_add ( ( __size_of_43 ( ( ( * node ) . left ) .cast_const() , ) ) . wrapping_add ( 1_usize ) ) ;
node = ( * node ) . right ;
} else { node = ( * node ) . left ;
} } return order ;
} pub unsafe fn insert ( this: LvalueRef<Self> , __return: *mut (__gnu_pbds_detail___tree_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let value =  value.as_ptr() as *const i32  ; let key : *const i32 =  (__gnu_pbds_detail___entry_int____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ;
;
;
let mut parent : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
let mut is_left : bool = true ;
;
;
'loop_: while ! ( node ).is_null() { parent = node ;
if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) { node = ( * node ) . left ;
is_left = true ;
} else if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { node = ( * node ) . right ;
is_left = false ;
} else { __return .write ( ( { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, node ) ;
__v }  ,  false  ) ) ;
return ;
;
} } let mut added : *mut __gnu_pbds_detail___tree_node_int_ = { let __p: *mut __gnu_pbds_detail___tree_node_int_  = Box::leak(Box::new(<__gnu_pbds_detail___tree_node_int_ >::zero_init())); __gnu_pbds_detail___tree_node_int_::constructor_1(__p, LvalueRef::bind(value )) ;
__p } ;
;
;
( * added ) . __base . parent = parent ;
if is_left { ( * parent ) . left =  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ;
} else { ( * parent ) . right =  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ;
} __rebalance_51 (  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   , ( * this ) . header_ , ) ;
__return .write ( ( { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ) ;
__v }  ,  true  ) ) ;
return ;
;
} pub unsafe fn erase_34 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> bool { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; let mut node : *mut __gnu_pbds_detail___tree_node_base = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_node ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ;
;
;
if   ( node ) == ( ( * this ) . header_ )   { return false ;
} __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::remove ( LvalueRef::bind(this ) , node , ) ;
return true ;
} pub unsafe fn erase_35 ( this: LvalueRef<Self> , mut it : __gnu_pbds_detail___tree_iterator_int__true_ , ) -> __gnu_pbds_detail___tree_iterator_int__true_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let mut next : *mut __gnu_pbds_detail___tree_node_base = __next_45 ( __gnu_pbds_detail___tree_iterator_int__true_::__node ( LvalueRef::bind(&raw const it ) , ) , ) ;
;
;
__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::remove ( LvalueRef::bind(this ) , __gnu_pbds_detail___tree_iterator_int__true_::__node ( LvalueRef::bind(&raw const it ) , ) , ) ;
return { let mut __v: __gnu_pbds_detail___tree_iterator_int__true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_int__true_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ;   { let _node: *mut __gnu_pbds_detail___tree_node_base  = ( * ( * this ) . header_ ) . left ; __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , _node , ) }   ;
( * ( * this ) . header_ ) . left = std::ptr::null_mut() ;
} pub unsafe fn join ( this: LvalueRef<Self> , other: LvalueRef<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >, ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let other =  other.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ;   { let __object = this ; let _first: __gnu_pbds_detail___tree_iterator_int__true_  = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ; let _last: __gnu_pbds_detail___tree_iterator_int__true_  = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ; __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_from_range_9_class___gnu_pbds_detail___tree_iterator_int__true_ ( LvalueRef::bind(__object) , _first , _last , ) }   ;
__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn split ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, other: LvalueRef<__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >, ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; let other =  other.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
{ let mut it : __gnu_pbds_detail___tree_iterator_int__true_ = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::upper_bound_27 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
'loop_: while { temporary!(__tmp_20: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());  { let _a: *const __gnu_pbds_detail___tree_iterator_int__true_  = & it ; temporary!(__tmp_20 = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(this ) , ) ); operator_ne_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_20 ) , ) }   } { 'for_body: { { let mut __v: (__gnu_pbds_detail___tree_iterator_int__true_, bool)  = ZeroInitialization::zero_init(); __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(&raw mut ( * other ) ) , &raw mut __v , LvalueRef ::bind ( & ( * ((__gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *const i32 ) ) ) , ) ;
} ;
} MoveAssignable::move_assign((& mut it ).bind_lvalue(), (& mut (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::erase_35 ( LvalueRef::bind(this ) , it , ) )).bind_rvalue()).as_ptr() ;
} } } unsafe fn key_of ( mut node : *const __gnu_pbds_detail___tree_node_base , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (__gnu_pbds_detail___entry_int____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( & ( * (derived_ptr!(node , __gnu_pbds_detail___tree_node_int_, __base) as *const __gnu_pbds_detail___tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn first ( this: LvalueRef<Const<Self>> , ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
'loop_: while ! ( ( * node ) . left ).is_null() { node = ( * node ) . left ;
} return node ;
} unsafe fn lower ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; let mut result : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
{ let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { node = ( * node ) . right ;
} else { result = node ;
node = ( * node ) . left ;
} ;
} } return result ;
} unsafe fn upper ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; let mut result : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
{ let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) { result = node ;
node = ( * node ) . left ;
} else { node = ( * node ) . right ;
} ;
} } return result ;
} unsafe fn find_node ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const i32  ; let mut node : *mut __gnu_pbds_detail___tree_node_base = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( node ) != ( ( * this ) . header_ )   ) && ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { ( * this ) . header_ } else { node } ;
} unsafe fn nth ( this: LvalueRef<Const<Self>> , mut order : usize , ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { let mut left : usize = __size_of_43 ( ( ( * node ) . left ) .cast_const() , ) ;
;
;
if   ( order ) == ( left )   { return node ;
} if   ( order ) < ( left )   { node = ( * node ) . left ;
} else { order = ( order ) . wrapping_sub ( ( left ) . wrapping_add ( 1_usize ) ) ;
node = ( * node ) . right ;
} } return ( * this ) . header_ ;
} unsafe fn remove ( this: LvalueRef<Self> , mut node : *mut __gnu_pbds_detail___tree_node_base , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let mut changed : *mut __gnu_pbds_detail___tree_node_base = ( * node ) . parent ;
;
;
if ! ( ! ( ( * node ) . left ).is_null() ) {   { let _node: *mut __gnu_pbds_detail___tree_node_base  = node ; let _other: *mut __gnu_pbds_detail___tree_node_base  = ( * node ) . right ; __replace_48 ( _node , _other , ) }   ;
} else if ! ( ! ( ( * node ) . right ).is_null() ) {   { let _node: *mut __gnu_pbds_detail___tree_node_base  = node ; let _other: *mut __gnu_pbds_detail___tree_node_base  = ( * node ) . left ; __replace_48 ( _node , _other , ) }   ;
} else { let mut next : *mut __gnu_pbds_detail___tree_node_base = __next_45 ( node , ) ;
;
;
changed = if   ( ( * next ) . parent ) == ( node )   { next } else { ( * next ) . parent } ;
  { let _node: *mut __gnu_pbds_detail___tree_node_base  = next ; let _other: *mut __gnu_pbds_detail___tree_node_base  = ( * next ) . right ; __replace_48 ( _node , _other , ) }   ;
( * next ) . left = ( * node ) . left ;
( * ( * next ) . left ) . parent = next ;
( * next ) . right = ( * node ) . right ;
if ! ( ( * next ) . right ).is_null() { ( * ( * next ) . right ) . parent = next ;
} __replace_48 ( node , next , ) ;
} __rebalance_51 ( changed , ( * this ) . header_ , ) ;
{ let __p =  derived_ptr!(node , __gnu_pbds_detail___tree_node_int_, __base) as *mut __gnu_pbds_detail___tree_node_int_   ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} unsafe fn destroy ( this: LvalueRef<Self> , mut node : *mut __gnu_pbds_detail___tree_node_base , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; if ! ( node ).is_null() { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , ( * node ) . left , ) ;
__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , ( * node ) . right , ) ;
{ let __p =  derived_ptr!(node , __gnu_pbds_detail___tree_node_int_, __base) as *mut __gnu_pbds_detail___tree_node_int_   ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} } pub unsafe fn copy_from_range_9_class___gnu_pbds_detail___tree_iterator_int__true_ ( this: LvalueRef<Self> , mut first : __gnu_pbds_detail___tree_iterator_int__true_ , mut last : __gnu_pbds_detail___tree_iterator_int__true_ , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; 'loop_: while   { let _a: *const __gnu_pbds_detail___tree_iterator_int__true_  = & first ; operator_ne_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { 'for_body: { { let mut __v: (__gnu_pbds_detail___tree_iterator_int__true_, bool)  = ZeroInitialization::zero_init(); __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * ((__gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const i32 ) ) ) , ) ;
} ;
} __gnu_pbds_detail___tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn default() -> Self { unsafe { __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { header_ : (Box::leak(Box::<__gnu_pbds_detail___tree_node_base >::new(<__gnu_pbds_detail___tree_node_base >::default() )) as *mut __gnu_pbds_detail___tree_node_base ) , compare_ : <std_less_int_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__
{
    header_: *mut __gnu_pbds_detail___tree_node_base,
    compare_: std_greater_std_basic_string_char__,
}
impl __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_5(this: *mut Self, other: LvalueRef<Const<__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >>, ) { let other =  other.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; (&raw mut (*this).header_).write( Box::leak(Box::<__gnu_pbds_detail___tree_node_base >::new(<__gnu_pbds_detail___tree_node_base >::default() )) as *mut __gnu_pbds_detail___tree_node_base   ); (&raw mut (*this).compare_).write(( * other ) . compare_ );   { let __object = this ; let _first: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_16 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_18 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_from_range_9_class___gnu_pbds_detail___tree_iterator_struct_std_pair_const_class_std_basic_string_char___int___true_ ( LvalueRef::bind(__object) , _first , _last , ) }   ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >, ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let other =  other.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap((& mut ( * this ) . compare_ ).bind_lvalue(), (& mut ( * other ) . compare_ ).bind_lvalue()) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return __size_of_43 ( ( ( * ( * this ) . header_ ) . left ) .cast_const() , ) ;
} pub unsafe fn begin_15 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::first ( LvalueRef::bind(( this ) .cast_const() ) , ) ) ;
__v } ;
} pub unsafe fn begin_16 ( this: LvalueRef<Const<Self>> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(&raw mut __v, __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::first ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn end_17 ( this: LvalueRef<Self> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_18 ( this: LvalueRef<Const<Self>> , ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn find_23 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_node ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn order_of_key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> usize { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut order : usize = 0_usize ;
;
;
let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { if std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { order = ( order ) . wrapping_add ( ( __size_of_43 ( ( ( * node ) . left ) .cast_const() , ) ) . wrapping_add ( 1_usize ) ) ;
node = ( * node ) . right ;
} else { node = ( * node ) . left ;
} } return order ;
} pub unsafe fn insert ( this: LvalueRef<Self> , __return: *mut (__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; let key : *const Vec<libc::c_char> =  (__gnu_pbds_detail___entry_std_basic_string_char___int_::__key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ;
;
;
let mut parent : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
let mut is_left : bool = true ;
;
;
'loop_: while ! ( node ).is_null() { parent = node ;
if std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) { node = ( * node ) . left ;
is_left = true ;
} else if std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { node = ( * node ) . right ;
is_left = false ;
} else { __return .write ( ( { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, node ) ;
__v }  ,  false  ) ) ;
return ;
;
} } let mut added : *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ = { let __p: *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<__gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init())); __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__::constructor_1(__p, LvalueRef::bind(value )) ;
__p } ;
;
;
( * added ) . __base . parent = parent ;
if is_left { ( * parent ) . left =  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ;
} else { ( * parent ) . right =  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ;
} __rebalance_51 (  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   , ( * this ) . header_ , ) ;
__return .write ( ( { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v,  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ) ;
__v }  ,  true  ) ) ;
return ;
;
} pub unsafe fn operator_index ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_22: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());temporary!(__tmp_21: (__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init()); (__gnu_pbds_detail___entry_std_basic_string_char___int_::__mapped ( LvalueRef ::bind ( & mut ( * ((__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(& ( *temporary!(__tmp_21,   { let __object = this ; temporary!(__tmp_22, __gnu_pbds_detail___entry_std_basic_string_char___int_::__make ( &raw mut __tmp_22 , LvalueRef ::bind ( key ) , ) ); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(__object) , &raw mut __tmp_21 , LvalueRef ::bind ( & mut __tmp_22 ) , ) }   )   ).0 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ).as_ptr() as *mut i32   } ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ;   { let _node: *mut __gnu_pbds_detail___tree_node_base  = ( * ( * this ) . header_ ) . left ; __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , _node , ) }   ;
( * ( * this ) . header_ ) . left = std::ptr::null_mut() ;
} unsafe fn key_of ( mut node : *const __gnu_pbds_detail___tree_node_base , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (__gnu_pbds_detail___entry_std_basic_string_char___int_::__key ( LvalueRef ::bind ( & ( * (derived_ptr!(node , __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn first ( this: LvalueRef<Const<Self>> , ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
'loop_: while ! ( ( * node ) . left ).is_null() { node = ( * node ) . left ;
} return node ;
} unsafe fn lower ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut result : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
{ let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { if std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { node = ( * node ) . right ;
} else { result = node ;
node = ( * node ) . left ;
} ;
} } return result ;
} unsafe fn find_node ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut __gnu_pbds_detail___tree_node_base { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut node : *mut __gnu_pbds_detail___tree_node_base = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( node ) != ( ( * this ) . header_ )   ) && ( std_greater_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { node } ;
} unsafe fn destroy ( this: LvalueRef<Self> , mut node : *mut __gnu_pbds_detail___tree_node_base , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; if ! ( node ).is_null() { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , ( * node ) . left , ) ;
__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , ( * node ) . right , ) ;
{ let __p =  derived_ptr!(node , __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut __gnu_pbds_detail___tree_node_std_pair_const_std_basic_string_char___int__   ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} } pub unsafe fn copy_from_range_9_class___gnu_pbds_detail___tree_iterator_struct_std_pair_const_class_std_basic_string_char___int___true_ ( this: LvalueRef<Self> , mut first : __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut last : __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; 'loop_: while   { let _a: *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_  = & first ; operator_ne_55 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { 'for_body: { { let mut __v: (__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool)  = ZeroInitialization::zero_init(); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * ((__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const (Vec<libc::c_char>, i32) ) ) ) , ) ;
} ;
} __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn default() -> Self { unsafe { __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { header_ : (Box::leak(Box::<__gnu_pbds_detail___tree_node_base >::new(<__gnu_pbds_detail___tree_node_base >::default() )) as *mut __gnu_pbds_detail___tree_node_base ) , compare_ : <std_greater_std_basic_string_char__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__
{
    header_: *mut __gnu_pbds_detail___tree_node_base,
    compare_: std_less_std_pair_int__int__,
}
impl __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn order_of_key ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<(i32, i32) >>, ) -> usize { let this =  this.as_ptr() as *const __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let key =  key.as_ptr() as *const (i32, i32)  ; let mut order : usize = 0_usize ;
;
;
let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
'loop_: while ! ( node ).is_null() { if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) { order = ( order ) . wrapping_add ( ( __size_of_43 ( ( ( * node ) . left ) .cast_const() , ) ) . wrapping_add ( 1_usize ) ) ;
node = ( * node ) . right ;
} else { node = ( * node ) . left ;
} } return order ;
} pub unsafe fn insert ( this: LvalueRef<Self> , __return: *mut (__gnu_pbds_detail___tree_iterator_std_pair_int__int___true_, bool) , value: LvalueRef<Const<(i32, i32) >>, ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; let value =  value.as_ptr() as *const (i32, i32)  ; let key : *const (i32, i32) =  (__gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const (i32, i32)   ;
;
;
let mut parent : *mut __gnu_pbds_detail___tree_node_base = ( * this ) . header_ ;
;
;
let mut node : *mut __gnu_pbds_detail___tree_node_base = ( * ( * this ) . header_ ) . left ;
;
;
let mut is_left : bool = true ;
;
;
'loop_: while ! ( node ).is_null() { parent = node ;
if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , ) { node = ( * node ) . left ;
is_left = true ;
} else if std_less_std_pair_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::key_of ( ( node ) .cast_const() , ) ).as_ptr() as *const (i32, i32)   ) , LvalueRef ::bind ( key ) , ) { node = ( * node ) . right ;
is_left = false ;
} else { __return .write ( ( { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v, node ) ;
__v }  ,  false  ) ) ;
return ;
;
} } let mut added : *mut __gnu_pbds_detail___tree_node_std_pair_int__int__ = { let __p: *mut __gnu_pbds_detail___tree_node_std_pair_int__int__  = Box::leak(Box::new(<__gnu_pbds_detail___tree_node_std_pair_int__int__ >::zero_init())); __gnu_pbds_detail___tree_node_std_pair_int__int__::constructor_1(__p, LvalueRef::bind(value )) ;
__p } ;
;
;
( * added ) . __base . parent = parent ;
if is_left { ( * parent ) . left =  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ;
} else { ( * parent ) . right =  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ;
} __rebalance_51 (  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   , ( * this ) . header_ , ) ;
__return .write ( ( { let mut __v: __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_  = ZeroInitialization::zero_init(); __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_::constructor_2(&raw mut __v,  base_ptr!(added , __base) as *mut __gnu_pbds_detail___tree_node_base   ) ;
__v }  ,  true  ) ) ;
return ;
;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ;   { let _node: *mut __gnu_pbds_detail___tree_node_base  = ( * ( * this ) . header_ ) . left ; __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , _node , ) }   ;
( * ( * this ) . header_ ) . left = std::ptr::null_mut() ;
} unsafe fn key_of ( mut node : *const __gnu_pbds_detail___tree_node_base , ) -> LvalueRef<Const<(i32, i32) >> { return LvalueRef ::bind (  (__gnu_pbds_detail___entry_std_pair_int__int_____gnu_pbds_null_type_::__key ( LvalueRef ::bind ( & ( * (derived_ptr!(node , __gnu_pbds_detail___tree_node_std_pair_int__int__, __base) as *const __gnu_pbds_detail___tree_node_std_pair_int__int__ ) ) . value ) , ) ).as_ptr() as *const (i32, i32)   ) ;
} unsafe fn destroy ( this: LvalueRef<Self> , mut node : *mut __gnu_pbds_detail___tree_node_base , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; if ! ( node ).is_null() { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , ( * node ) . left , ) ;
__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::destroy ( LvalueRef::bind(this ) , ( * node ) . right , ) ;
{ let __p =  derived_ptr!(node , __gnu_pbds_detail___tree_node_std_pair_int__int__, __base) as *mut __gnu_pbds_detail___tree_node_std_pair_int__int__   ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} } }
impl Destructible for __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__  ; __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { fn default() -> Self { unsafe { __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { header_ : (Box::leak(Box::<__gnu_pbds_detail___tree_node_base >::new(<__gnu_pbds_detail___tree_node_base >::default() )) as *mut __gnu_pbds_detail___tree_node_base ) , compare_ : <std_less_std_pair_int__int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___heap_node_int_ {
    pub value: i32,
    pub child: *mut __gnu_pbds_detail___heap_node_int_,
    pub sibling: *mut __gnu_pbds_detail___heap_node_int_,
    pub previous: *mut __gnu_pbds_detail___heap_node_int_,
}
impl __gnu_pbds_detail___heap_node_int_ {
    pub unsafe fn constructor_1(this: *mut Self, value: LvalueRef<Const<i32>>) {
        let value = value.as_ptr() as *const i32;
        (&raw mut (*this).value).write(*value);
        (&raw mut (*this).child).write(std::ptr::null_mut());
        (&raw mut (*this).sibling).write(std::ptr::null_mut());
        (&raw mut (*this).previous).write(std::ptr::null_mut());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct __gnu_pbds_detail___heap_node_std_pair_long__int__ {
    pub value: (i64, i32),
    pub child: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__,
    pub sibling: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__,
    pub previous: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__,
}
impl __gnu_pbds_detail___heap_node_std_pair_long__int__ {
    pub unsafe fn constructor_1(this: *mut Self, value: LvalueRef<Const<(i64, i32)>>) {
        let value = value.as_ptr() as *const (i64, i32);
        Constructor::construct(&raw mut (*this).value, ((value).bind_lvalue_const(),));
        (&raw mut (*this).child).write(std::ptr::null_mut());
        (&raw mut (*this).sibling).write(std::ptr::null_mut());
        (&raw mut (*this).previous).write(std::ptr::null_mut());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___heap_iterator_int_ {
    node_: *mut __gnu_pbds_detail___heap_node_int_,
}
impl __gnu_pbds_detail___heap_iterator_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut node: *mut __gnu_pbds_detail___heap_node_int_,
    ) {
        (&raw mut (*this).node_).write(node);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const __gnu_pbds_detail___heap_iterator_int_;
        return LvalueRef::bind(&(*(*this).node_).value);
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<__gnu_pbds_detail___heap_iterator_int_> {
        let this = this.as_ptr() as *mut __gnu_pbds_detail___heap_iterator_int_;
        if !((*(*this).node_).child).is_null() {
            (*this).node_ = (*(*this).node_).child;
            return LvalueRef::bind(&mut (*this));
        }
        'loop_: while !(!((*(*this).node_).sibling).is_null()) {
            'loop_: while (!((*(*this).node_).previous).is_null())
                && (((*(*(*this).node_).previous).child) != ((*this).node_))
            {
                (*this).node_ = (*(*this).node_).previous;
            }
            (*this).node_ = (*(*this).node_).previous;
            if !(!((*this).node_).is_null()) {
                return LvalueRef::bind(&mut (*this));
            }
        }
        (*this).node_ = (*(*this).node_).sibling;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<__gnu_pbds_detail___heap_iterator_int_>>,
    ) -> bool {
        let this = this.as_ptr() as *const __gnu_pbds_detail___heap_iterator_int_;
        let other = other.as_ptr() as *const __gnu_pbds_detail___heap_iterator_int_;
        return ((*this).node_) != ((*other).node_);
    }
    pub unsafe fn __node(this: LvalueRef<Const<Self>>) -> *mut __gnu_pbds_detail___heap_node_int_ {
        let this = this.as_ptr() as *const __gnu_pbds_detail___heap_iterator_int_;
        return (*this).node_;
    }
}
impl IteratorTraits for __gnu_pbds_detail___heap_iterator_int_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for __gnu_pbds_detail___heap_iterator_int_ {
    fn default() -> Self {
        unsafe {
            __gnu_pbds_detail___heap_iterator_int_ {
                node_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct __gnu_pbds_detail___heap_iterator_std_pair_long__int__ {
    node_: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__,
}
impl __gnu_pbds_detail___heap_iterator_std_pair_long__int__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut node: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__,
    ) {
        (&raw mut (*this).node_).write(node);
    }
}
impl IteratorTraits for __gnu_pbds_detail___heap_iterator_std_pair_long__int__ {
    type DifferenceType = isize;
    type ValueType = (i64, i32);
    type Pointer = *const (i64, i32);
    type Reference = LvalueRef<Const<(i64, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__
{
    root_: *mut __gnu_pbds_detail___heap_node_int_,
    size_: usize,
    compare_: std_less_int_,
}
impl
    __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__
{
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        return (*this).size_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> __gnu_pbds_detail___heap_iterator_int_ {
        let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        return {
            let mut __v: __gnu_pbds_detail___heap_iterator_int_ = ZeroInitialization::zero_init();
            __gnu_pbds_detail___heap_iterator_int_::constructor_2(&raw mut __v, (*this).root_);
            __v
        };
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> __gnu_pbds_detail___heap_iterator_int_ {
        let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        return <__gnu_pbds_detail___heap_iterator_int_>::default();
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        return LvalueRef::bind(&(*(*this).root_).value);
    }
    pub unsafe fn push(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> __gnu_pbds_detail___heap_iterator_int_ {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        let value = value.as_ptr() as *const i32;
        let mut node: *mut __gnu_pbds_detail___heap_node_int_ = {
            let __p: *mut __gnu_pbds_detail___heap_node_int_ =
                Box::leak(Box::new(<__gnu_pbds_detail___heap_node_int_>::zero_init()));
            __gnu_pbds_detail___heap_node_int_::constructor_1(__p, LvalueRef::bind(value));
            __p
        };
        (*this).root_ = {
            let _a: *mut __gnu_pbds_detail___heap_node_int_ = (*this).root_;
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , _a , node , )
        };
        (*this).size_.prefix_inc();
        return {
            let mut __v: __gnu_pbds_detail___heap_iterator_int_ = ZeroInitialization::zero_init();
            __gnu_pbds_detail___heap_iterator_int_::constructor_2(&raw mut __v, node);
            __v
        };
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        let mut old: *mut __gnu_pbds_detail___heap_node_int_ = (*this).root_;
        ( * this ) . root_ = __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge_siblings ( LvalueRef::bind(this ) , ( * old ) . child , ) ;
        {
            let __p = old;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).size_.prefix_dec();
    }
    pub unsafe fn modify(
        this: LvalueRef<Self>,
        mut it: __gnu_pbds_detail___heap_iterator_int_,
        value: LvalueRef<Const<i32>>,
    ) {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        let value = value.as_ptr() as *const i32;
        let mut node: *mut __gnu_pbds_detail___heap_node_int_ =
            __gnu_pbds_detail___heap_iterator_int_::__node(LvalueRef::bind(&raw const it));
        __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::take_out ( LvalueRef::bind(this ) , node , ) ;
        (*node).value = *value;
        (*this).root_ = {
            let _a: *mut __gnu_pbds_detail___heap_node_int_ = (*this).root_;
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , _a , node , )
        };
    }
    pub unsafe fn erase(this: LvalueRef<Self>, mut it: __gnu_pbds_detail___heap_iterator_int_) {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::take_out ( LvalueRef::bind(this ) , __gnu_pbds_detail___heap_iterator_int_::__node ( LvalueRef::bind(&raw const it ) , ) , ) ;
        {
            let __p =
                __gnu_pbds_detail___heap_iterator_int_::__node(LvalueRef::bind(&raw const it));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).size_.prefix_dec();
    }
    pub unsafe fn join(
        this: LvalueRef<Self>,
        other: LvalueRef<__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ >,
    ) {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        let other =  other.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        (*this).root_ = {
            let _a: *mut __gnu_pbds_detail___heap_node_int_ = (*this).root_;
            let _b: *mut __gnu_pbds_detail___heap_node_int_ = (*other).root_;
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , _a , _b , )
        };
        (*this).size_ = ((*this).size_).wrapping_add((*other).size_);
        (*other).root_ = std::ptr::null_mut();
        (*other).size_ = 0_usize;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        'loop_: while ! ( __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(this ) , ) ;
}
    }
    unsafe fn merge(
        this: LvalueRef<Self>,
        mut a: *mut __gnu_pbds_detail___heap_node_int_,
        mut b: *mut __gnu_pbds_detail___heap_node_int_,
    ) -> *mut __gnu_pbds_detail___heap_node_int_ {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        if (!(!(a).is_null())) || (!(!(b).is_null())) {
            return if !(a).is_null() { a } else { b };
        }
        if {
            let _a: *const i32 = &(*a).value;
            let _b: *const i32 = &(*b).value;
            std_less_int_::operator_call(
                LvalueRef::bind(&raw const (*this).compare_),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            swap((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
        }
        (*b).sibling = (*a).child;
        if !((*b).sibling).is_null() {
            (*(*b).sibling).previous = b;
        }
        (*b).previous = a;
        (*a).child = b;
        return a;
    }
    unsafe fn merge_siblings(
        this: LvalueRef<Self>,
        mut first: *mut __gnu_pbds_detail___heap_node_int_,
    ) -> *mut __gnu_pbds_detail___heap_node_int_ {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        let mut pairs: *mut __gnu_pbds_detail___heap_node_int_ = std::ptr::null_mut();
        'loop_: while !(first).is_null() {
            let mut a: *mut __gnu_pbds_detail___heap_node_int_ = first;
            let mut b: *mut __gnu_pbds_detail___heap_node_int_ = (*a).sibling;
            first = if !(b).is_null() {
                (*b).sibling
            } else {
                std::ptr::null_mut()
            };
            (*a).sibling = {
                (*a).previous = std::ptr::null_mut();
                (*a).previous
            };
            if !(b).is_null() {
                (*b).sibling = {
                    (*b).previous = std::ptr::null_mut();
                    (*b).previous
                };
            }
            let mut merged : *mut __gnu_pbds_detail___heap_node_int_ = __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , a , b , ) ;
            (*merged).sibling = pairs;
            pairs = merged;
        }
        let mut result: *mut __gnu_pbds_detail___heap_node_int_ = std::ptr::null_mut();
        'loop_: while !(pairs).is_null() {
            let mut next: *mut __gnu_pbds_detail___heap_node_int_ = (*pairs).sibling;
            (*pairs).sibling = std::ptr::null_mut();
            result = __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , result , pairs , ) ;
            pairs = next;
        }
        return result;
    }
    unsafe fn take_out(this: LvalueRef<Self>, mut node: *mut __gnu_pbds_detail___heap_node_int_) {
        let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ;
        let mut children : *mut __gnu_pbds_detail___heap_node_int_ = __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge_siblings ( LvalueRef::bind(this ) , ( * node ) . child , ) ;
        (*node).child = std::ptr::null_mut();
        if (node) == ((*this).root_) {
            (*this).root_ = children;
            return;
        }
        if ((*(*node).previous).child) == (node) {
            (*(*node).previous).child = (*node).sibling;
        } else {
            (*(*node).previous).sibling = (*node).sibling;
        }
        if !((*node).sibling).is_null() {
            (*(*node).sibling).previous = (*node).previous;
        }
        (*node).sibling = {
            (*node).previous = std::ptr::null_mut();
            (*node).previous
        };
        (*this).root_ = {
            let _a: *mut __gnu_pbds_detail___heap_node_int_ = (*this).root_;
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , _a , children , )
        };
    }
}
impl Destructible for __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__  ; __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::clear ( LvalueRef::bind(this ) , ) ;
} }
impl Default for __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn default() -> Self { unsafe { __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { root_ : std::ptr::null_mut() , size_ : 0_usize , compare_ : <std_less_int_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
pub struct __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__
{
    root_: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__,
    size_: usize,
    compare_: std_greater_std_pair_long__int__,
}
impl __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; return   ( ( * this ) . size_ ) == ( 0_usize )   ;
} pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(i64, i32) >> { let this =  this.as_ptr() as *const __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; return LvalueRef ::bind ( & ( * ( * this ) . root_ ) . value ) ;
} pub unsafe fn push ( this: LvalueRef<Self> , value: LvalueRef<Const<(i64, i32) >>, ) -> __gnu_pbds_detail___heap_iterator_std_pair_long__int__ { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; let value =  value.as_ptr() as *const (i64, i32)  ; let mut node : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = { let __p: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__  = Box::leak(Box::new(<__gnu_pbds_detail___heap_node_std_pair_long__int__ >::zero_init())); __gnu_pbds_detail___heap_node_std_pair_long__int__::constructor_1(__p, LvalueRef::bind(value )) ;
__p } ;
;
;
( * this ) . root_ =   { let _a: *mut __gnu_pbds_detail___heap_node_std_pair_long__int__  = ( * this ) . root_ ; __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , _a , node , ) }   ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: __gnu_pbds_detail___heap_iterator_std_pair_long__int__  = ZeroInitialization::zero_init(); __gnu_pbds_detail___heap_iterator_std_pair_long__int__::constructor_2(&raw mut __v, node ) ;
__v } ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; let mut old : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = ( * this ) . root_ ;
;
;
( * this ) . root_ = __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge_siblings ( LvalueRef::bind(this ) , ( * old ) . child , ) ;
{ let __p = old ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; 'loop_: while ! ( __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(( this ) .cast_const() ) , ) ) { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(this ) , ) ;
} } unsafe fn merge ( this: LvalueRef<Self> , mut a : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ , mut b : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ , ) -> *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; if ( ! ( ! ( a ).is_null() ) ) || ( ! ( ! ( b ).is_null() ) ) { return if ! ( a ).is_null() { a } else { b } ;
} if   { let _a: *const (i64, i32)  = & ( * a ) . value ; let _b: *const (i64, i32)  = & ( * b ) . value ; std_greater_std_pair_long__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut a ).bind_lvalue(), (& mut b ).bind_lvalue()) ;
} ( * b ) . sibling = ( * a ) . child ;
if ! ( ( * b ) . sibling ).is_null() { ( * ( * b ) . sibling ) . previous = b ;
} ( * b ) . previous = a ;
( * a ) . child = b ;
return a ;
} unsafe fn merge_siblings ( this: LvalueRef<Self> , mut first : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ , ) -> *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; let mut pairs : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = std::ptr::null_mut() ;
;
;
'loop_: while ! ( first ).is_null() { let mut a : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = first ;
;
;
let mut b : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = ( * a ) . sibling ;
;
;
first = if ! ( b ).is_null() { ( * b ) . sibling } else { std::ptr::null_mut() } ;
( * a ) . sibling = { ( * a ) . previous = std::ptr::null_mut() ;
( * a ) . previous } ;
if ! ( b ).is_null() { ( * b ) . sibling = { ( * b ) . previous = std::ptr::null_mut() ;
( * b ) . previous } ;
} let mut merged : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , a , b , ) ;
;
;
( * merged ) . sibling = pairs ;
pairs = merged ;
} let mut result : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = std::ptr::null_mut() ;
;
;
'loop_: while ! ( pairs ).is_null() { let mut next : *mut __gnu_pbds_detail___heap_node_std_pair_long__int__ = ( * pairs ) . sibling ;
;
;
( * pairs ) . sibling = std::ptr::null_mut() ;
result = __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::merge ( LvalueRef::bind(this ) , result , pairs , ) ;
pairs = next ;
} return result ;
} }
impl Destructible for __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__  ; __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::clear ( LvalueRef::bind(this ) , ) ;
} }
impl Default for __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { fn default() -> Self { unsafe { __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { root_ : std::ptr::null_mut() , size_ : 0_usize , compare_ : <std_greater_std_pair_long__int__ >::default() , } } } }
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
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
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
pub unsafe fn __cpp2rust_tree_next_56(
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
pub unsafe fn __cpp2rust_tree_previous_57(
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
pub unsafe fn __cpp2rust_tree_replace_58(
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
pub unsafe fn __cpp2rust_tree_rotate_left_59(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_58(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_60(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_58(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_61(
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
                __cpp2rust_tree_rotate_left_59(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_60(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_60(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_59(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
pub unsafe fn __cpp2rust_tree_is_black_62(mut link: *const std___cpp2rust_tree_link) -> bool {
    return ((link).is_null()) || (!((*link).red));
}
pub unsafe fn __cpp2rust_tree_erase_63(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    if (link) == ((*header).left) {
        (*header).left = if ((*header).left) == ((*header).right) {
            header
        } else {
            __cpp2rust_tree_next_56(link)
        };
        if ((*header).left) == (header) {
            (*header).right = header;
        }
    } else if (link) == ((*header).right) {
        (*header).right = __cpp2rust_tree_previous_57(link);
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
        __cpp2rust_tree_replace_58(header, link, child);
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
            __cpp2rust_tree_replace_58(header, next, child);
            (*next).right = (*link).right;
            (*(*next).right).parent = next;
        }
        __cpp2rust_tree_replace_58(header, link, next);
        (*next).left = (*link).left;
        (*(*next).left).parent = next;
        (*next).red = (*link).red;
    }
    if !(was_black) {
        return;
    }
    'loop_: while ((child) != ((*header).parent))
        && (__cpp2rust_tree_is_black_62((child).cast_const()))
    {
        if (child) == ((*parent).left) {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).right;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_left_59(header, parent);
                sibling = (*parent).right;
            }
            if (__cpp2rust_tree_is_black_62(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_62(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_62(((*sibling).right).cast_const()) {
                (*(*sibling).left).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_right_60(header, sibling);
                sibling = (*parent).right;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).right).red = false;
            __cpp2rust_tree_rotate_left_59(header, parent);
        } else {
            let mut sibling: *mut std___cpp2rust_tree_link = (*parent).left;
            if (*sibling).red {
                (*sibling).red = false;
                (*parent).red = true;
                __cpp2rust_tree_rotate_right_60(header, parent);
                sibling = (*parent).left;
            }
            if (__cpp2rust_tree_is_black_62(((*sibling).left).cast_const()))
                && (__cpp2rust_tree_is_black_62(((*sibling).right).cast_const()))
            {
                (*sibling).red = true;
                child = parent;
                parent = (*parent).parent;
                continue 'loop_;
            }
            if __cpp2rust_tree_is_black_62(((*sibling).left).cast_const()) {
                (*(*sibling).right).red = false;
                (*sibling).red = true;
                __cpp2rust_tree_rotate_left_59(header, sibling);
                sibling = (*parent).left;
            }
            (*sibling).red = (*parent).red;
            (*parent).red = false;
            (*(*sibling).left).red = false;
            __cpp2rust_tree_rotate_right_60(header, parent);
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
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_next_56((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        let mut old: std___cpp2rust_tree_iterator_int__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_56((*this).__link_);
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_previous_57((*this).__link_);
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
pub unsafe fn operator_eq_64(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_65(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_17 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn rbegin_24 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__  = ZeroInitialization::zero_init(); std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ) ;
__v } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return   ( ( * this ) . size_ ) == ( 0_usize )   ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn erase_47 ( this: LvalueRef<Self> , mut position : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut next : *mut std___cpp2rust_tree_link = __cpp2rust_tree_next_56 ( position . __link_ , ) ;
;
;
  { let __object = ( this ) .cast_const() ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__detach ( LvalueRef::bind(this ) , position . __link_ , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(__object) , _node , ) }   ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, next ) ;
__v } ;
} pub unsafe fn erase_48 ( this: LvalueRef<Self> , mut first : std___cpp2rust_tree_iterator_int__true_ , mut last : std___cpp2rust_tree_iterator_int__true_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if { temporary!(__tmp_23: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());temporary!(__tmp_24: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());(   { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & first ; temporary!(__tmp_23 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(this ) , ) ); operator_eq_64 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_23 ) , ) }   ) && (   { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & last ; temporary!(__tmp_24 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ); operator_eq_64 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_24 ) , ) }   ) } { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ;
} 'loop_: while   { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & first ; operator_ne_65 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { MoveAssignable::move_assign((& mut first ).bind_lvalue(), (& mut (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_47 ( LvalueRef::bind(this ) , first , ) )).bind_rvalue()).as_ptr() ;
} return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, last . __link_ ) ;
__v } ;
} pub unsafe fn erase_49 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; object!(range,  (std___cpp2rust_tree_iterator_int__true_, std___cpp2rust_tree_iterator_int__true_)  , |range| std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::equal_range_64 ( LvalueRef::bind(this ) , range , LvalueRef ::bind ( key ) , ) ); ;
;
let mut old_size : usize = ( * this ) . size_ ;
;
;
  { let _first: std___cpp2rust_tree_iterator_int__true_  = (range ).0 ; let _last: std___cpp2rust_tree_iterator_int__true_  = (range ).1 ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_48 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
return ( old_size ) . wrapping_sub ( ( * this ) . size_ ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn upper_bound_62 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__upper_bound_82_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn equal_range_64 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, std___cpp2rust_tree_iterator_int__true_) , key: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , )  ,  std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::upper_bound_62 ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , )  ) ) ;
return ;
;
} pub unsafe fn __detach ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_tree_erase_63 ( ( * this ) . header_ , link , ) ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_25: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_25 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_65 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_25 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_57 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_61 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { return { temporary!(__tmp_26: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_26, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_26 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __upper_bound_82_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t : __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ = <__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() ;
    let _dtor_t = DestroyGuard::new(&raw mut t);
    object!(
        s,
        std_set_int__std_less_int___std_allocator_int__::constructor_1()
    );
    let mut x: u32 = 12345_u32;
    let mut rnd: FnPtr<fn() -> u32> = lambda!(
        {
            let x: *mut u32 = &mut x;
        },
        || -> u32 {
            return {
                (*x) = ((*x).wrapping_mul(1103515245_u32)).wrapping_add(12345_u32);
                ((*x) >> (16)).wrapping_rem(500_u32)
            };
        }
    );
    let mut same: bool = true;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5000) {
            'for_body: {
                let mut v: i32 = rnd.call() as i32;
                if (rnd.call()).wrapping_rem(3_u32) != 0 {
                    {
                        temporary!(__tmp_27: (__gnu_pbds_detail___tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());
                        temporary!(__tmp_28: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());
                        same = ( ( same as i32 ) & ( (   (   ( ( *temporary!(__tmp_27, __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(&raw mut t ) , &raw mut __tmp_27 , LvalueRef ::bind ( & v ) , ) )   ).1 ) as i32   ) == (   ( ( *temporary!(__tmp_28, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(&raw mut s . __base ) , &raw mut __tmp_28 , LvalueRef ::bind ( & v ) , ) )   ).1 ) as i32   )   ) as i32 ) ) != 0
                    };
                } else {
                    same = ( ( same as i32 ) & ( (   (   __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::erase_34 ( LvalueRef::bind(&raw mut t ) , LvalueRef ::bind ( & v ) , ) as i32   ) == (   (   ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::erase_49 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & v ) , ) ) != ( 0_usize )   ) as i32   )   ) as i32 ) ) != 0 ;
                }
                same = ( ( same as i32 ) & ( ( (   ( __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const t ) , ) ) == ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(&raw const s . __base ) , ) )   ) && (   ( __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::order_of_key ( LvalueRef::bind(&raw const t ) , LvalueRef ::bind ( & v ) , ) ) == (   ( { let _first: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ; let _last: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & v ) , ) ; distance_66 ( _first , _last , ) } ) as usize   )   ) ) as i32 ) ) != 0 ;
                if ! ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::empty ( LvalueRef::bind(&raw const s . __base ) , ) ) { let mut k : usize = (   rnd .call ( ) as usize   ) . wrapping_rem ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::size ( LvalueRef::bind(&raw const s . __base ) , ) ) ;
;
;
{ temporary!(__tmp_29: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());temporary!(__tmp_30: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());same = ( ( same as i32 ) & ( (   (   * ((__gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_29 = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_by_order_29 ( LvalueRef::bind(&raw mut t ) , k , ) ) ) ) ) , ) ).as_ptr() as *const i32 )   ) == (   * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = next_67 ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ,   k as isize   , ) ) ) ) ) , ) ).as_ptr() as *const i32 )   )   ) as i32 ) ) != 0 } ;
}
                let mut lb : __gnu_pbds_detail___tree_iterator_int__true_ = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::lower_bound_25 ( LvalueRef::bind(&raw mut t ) , LvalueRef ::bind ( & v ) , ) ;
                let mut sl : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(&raw mut s . __base ) , LvalueRef ::bind ( & v ) , ) ;
                {
                    temporary!(__tmp_31: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_32: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_33: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
                    same = ((same as i32)
                        & ((((({
                            let _a: *const __gnu_pbds_detail___tree_iterator_int__true_ = &lb;
                            temporary!(__tmp_31 = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(&raw mut t ) , ) );
                            operator_eq_52(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_31))
                        }) as i32)
                            == (({
                                let _a: *const std___cpp2rust_tree_iterator_int__true_ = &sl;
                                temporary!(__tmp_32 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut s . __base ) , ) );
                                operator_eq_64(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_32))
                            }) as i32)) && (({
                            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &sl;
                            temporary!(__tmp_33 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut s . __base ) , ) );
                            operator_eq_64(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_33))
                        })
                            || ((*((__gnu_pbds_detail___tree_iterator_int__true_::operator_deref(
                                LvalueRef::bind(&raw const lb),
                            ))
                            .as_ptr() as *const i32))
                                == (*((std___cpp2rust_tree_iterator_int__true_::operator_deref(
                                    LvalueRef::bind(&raw const sl),
                                ))
                                .as_ptr() as *const i32))))) as i32))
                        != 0
                };
            }
            i.prefix_inc();
        }
    }
    let mut si : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
    {
        let mut __begin1 : __gnu_pbds_detail___tree_iterator_int__true_ = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(&raw mut t ) , ) ;
        let mut __end1 : __gnu_pbds_detail___tree_iterator_int__true_ = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(&raw mut t ) , ) ;
        'loop_: while {
            let _a: *const __gnu_pbds_detail___tree_iterator_int__true_ = &__begin1;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let mut v: i32 = *((__gnu_pbds_detail___tree_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32);
                {
                    temporary!(__tmp_34: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
                    same = ( ( same as i32 ) & ( (   ( v ) == (   * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_34 = std___cpp2rust_tree_iterator_int__true_ :: operator_post_inc_7 ( LvalueRef::bind(&raw mut si ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *const i32 )   )   ) as i32 ) ) != 0
                };
            }
            __gnu_pbds_detail___tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    let mut ri : std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::rbegin_24 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
    {
        let mut it : std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::rbegin_19 ( LvalueRef::bind(&raw mut t ) , ) ;
        'loop_: while {
            temporary!(__tmp_35: std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ = ZeroInitialization::zero_init());
            {
                let _a: *const std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ =
                    &it;
                temporary!(__tmp_35 = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::rend_21 ( LvalueRef::bind(&raw mut t ) , ) );
                operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_35))
            }
        } {
            'for_body: {
                {
                    temporary!(__tmp_36: std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ = ZeroInitialization::zero_init());
                    same = ( ( same as i32 ) & ( (   (   * ((std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *const i32 )   ) == (   * ((std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_36 = std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ri ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *const i32 )   )   ) as i32 ) ) != 0
                };
            }
            std_reverse_iterator___gnu_pbds_detail___tree_iterator_int__true__::operator_inc_8(
                LvalueRef::bind(&raw mut it),
            );
        }
    }
    {
        temporary!(__tmp_37: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d %zu %d\n" .as_ptr() as *const libc::c_char ,     same as i32     ,   __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const t ) , )   ,     ( { temporary!(__tmp_37 =   { let __object = &raw mut t ; let _order: usize  = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const t ) , ) ; __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_by_order_29 ( LvalueRef::bind(__object) , _order , ) }   ); temporary!(__tmp_38 = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(&raw mut t ) , ) ); operator_eq_52 ( LvalueRef ::bind ( & mut __tmp_37 ) , LvalueRef ::bind ( & mut __tmp_38 ) , ) } ) as i32     , )
    };
    let mut m : __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ = <__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() ;
    let _dtor_m = DestroyGuard::new(&raw mut m);
    {
        temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_39 = std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_39 ) , ) }   ).as_ptr() as *mut i32 ) ) = 1
    };
    {
        temporary!(__tmp_40: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_40 = std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_40 ) , ) }   ).as_ptr() as *mut i32 ) ) += 2
    };
    {
        temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_41 = std::slice::from_raw_parts(
                    c"c".as_ptr(),
                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_41 ) , )
        }
    };
    {
        temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_42 = std::slice::from_raw_parts( c"b" .as_ptr()  , (0..).take_while(|&i| *(c"b" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_42 ) , ) }   ).as_ptr() as *mut i32 ) ) .postfix_inc()
    };
    {
        let mut __begin1 : __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(&raw mut m ) , ) ;
        let mut __end1 : __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(&raw mut m ) , ) ;
        'loop_: while {
            let _a: *const __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & __begin1 ;
            operator_ne_54(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let p : *mut (Vec<libc::c_char>, i32) = & mut ( * ((__gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ;
                libc::printf(
                    c"%s=%d ".as_ptr() as *const libc::c_char,
                    ((*p).0).as_ptr(),
                    (*p).1,
                );
            }
            __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_43: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_46: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(
                    __tmp_43 = std::slice::from_raw_parts(
                        c"b".as_ptr(),
                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::order_of_key ( LvalueRef::bind(&raw const m ) , LvalueRef ::bind ( & mut __tmp_43 ) , )
            },
            ({
                temporary!(
                    __tmp_44 = {
                        temporary!(
                            __tmp_45 = std::slice::from_raw_parts(
                                c"zz".as_ptr(),
                                (0..).take_while(|&i| *(c"zz".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        );
                        __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::find_23 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut __tmp_45 ) , )
                    }
                );
                temporary!(__tmp_46 = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::end_17 ( LvalueRef::bind(&raw mut m ) , ) );
                operator_eq_53(
                    LvalueRef::bind(&mut __tmp_44),
                    LvalueRef::bind(&mut __tmp_46),
                )
            }) as i32,
        )
    };
    object!(copy, __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::constructor_5(LvalueRef::bind(& m )));
    {
        temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_47 = std::slice::from_raw_parts( c"d" .as_ptr()  , (0..).take_while(|&i| *(c"d" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ :: operator_index ( LvalueRef::bind(&raw mut copy ) , LvalueRef ::bind ( & mut __tmp_47 ) , ) }   ).as_ptr() as *mut i32 ) ) = 4
    };
    __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::swap ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & mut copy ) , ) ;
    {
        temporary!(__tmp_48: __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %zu %s\n" .as_ptr() as *const libc::c_char ,   __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const m ) , )   ,   __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const copy ) , )   ,   ((  * __gnu_pbds_detail___tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_48 = __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(&raw mut m ) , ) ) ) ) ) , )   ).0 ).as_ptr()   , )
    };
    let mut ms : __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ = <__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() ;
    let _dtor_ms = DestroyGuard::new(&raw mut ms);
    {
        temporary!(__tmp_49: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_49 = (3, 0));
                __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(&raw mut ms ) , &raw mut __v , LvalueRef ::bind ( & mut __tmp_49 ) , )
            };
        }
    };
    {
        temporary!(__tmp_50: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_50 = (3, 1));
                __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(&raw mut ms ) , &raw mut __v , LvalueRef ::bind ( & mut __tmp_50 ) , )
            };
        }
    };
    {
        temporary!(__tmp_51: (i32, i32) = ZeroInitialization::zero_init());
        {
            let mut __v: (
                __gnu_pbds_detail___tree_iterator_std_pair_int__int___true_,
                bool,
            ) = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_51 = (1, 2));
                __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(&raw mut ms ) , &raw mut __v , LvalueRef ::bind ( & mut __tmp_51 ) , )
            };
        }
    };
    {
        temporary!(__tmp_52: (i32, i32) = ZeroInitialization::zero_init());
        libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_52 = (3, 1));
            __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::order_of_key ( LvalueRef::bind(&raw const ms ) , LvalueRef ::bind ( & mut __tmp_52 ) , )
        })
    };
    let mut lo : __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ = <__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() ;
    let _dtor_lo = DestroyGuard::new(&raw mut lo);
    let mut hi : __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ = <__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ >::default() ;
    let _dtor_hi = DestroyGuard::new(&raw mut hi);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (10) {
            'for_body: {
                {
                    let mut __v: (__gnu_pbds_detail___tree_iterator_int__true_, bool) =
                        ZeroInitialization::zero_init();
                    __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::insert ( LvalueRef::bind(&raw mut lo ) , &raw mut __v , LvalueRef ::bind ( & i ) , ) ;
                };
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_53 = 6);
            __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::split ( LvalueRef::bind(&raw mut lo ) , LvalueRef ::bind ( & mut __tmp_53 ) , LvalueRef ::bind ( & mut hi ) , )
        }
    };
    {
        temporary!(__tmp_54: __gnu_pbds_detail___tree_iterator_int__true_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %zu %d\n" .as_ptr() as *const libc::c_char ,   __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const lo ) , )   ,   __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const hi ) , )   ,     * ((__gnu_pbds_detail___tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_54 = __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::begin_15 ( LvalueRef::bind(&raw mut hi ) , ) ) ) ) ) , ) ).as_ptr() as *const i32 )     , )
    };
    __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::join ( LvalueRef::bind(&raw mut lo ) , LvalueRef ::bind ( & mut hi ) , ) ;
    libc:: printf ( c"%zu %zu\n" .as_ptr() as *const libc::c_char ,   __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const lo ) , )   ,   __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::size ( LvalueRef::bind(&raw const hi ) , )   , ) ;
    let mut q : __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ = <__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ >::default() ;
    let _dtor_q = DestroyGuard::new(&raw mut q);
    let mut r : __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ = <__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ >::default() ;
    let _dtor_r = DestroyGuard::new(&raw mut r);
    let mut it: __gnu_pbds_detail___heap_iterator_int_ = {
        temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_55 = 5);
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(&raw mut q ) , LvalueRef ::bind ( & mut __tmp_55 ) , )
        }
    };
    {
        temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_56 = 9);
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(&raw mut q ) , LvalueRef ::bind ( & mut __tmp_56 ) , )
        }
    };
    {
        temporary!(__tmp_57: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_57 = 7);
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(&raw mut q ) , LvalueRef ::bind ( & mut __tmp_57 ) , )
        }
    };
    {
        temporary!(__tmp_58: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_58 = 20);
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(&raw mut r ) , LvalueRef ::bind ( & mut __tmp_58 ) , )
        }
    };
    {
        temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_59 = 30);
            __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::modify ( LvalueRef::bind(&raw mut q ) , it , LvalueRef ::bind ( & mut __tmp_59 ) , )
        }
    };
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(&raw const q ) , ) ).as_ptr() as *const i32 )     , ) ;
    __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::erase ( LvalueRef::bind(&raw mut q ) , it , ) ;
    __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::join ( LvalueRef::bind(&raw mut q ) , LvalueRef ::bind ( & mut r ) , ) ;
    let mut sum: i32 = 0;
    {
        let mut __begin1 : __gnu_pbds_detail___heap_iterator_int_ = __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::begin ( LvalueRef::bind(&raw const q ) , ) ;
        let mut __end1 : __gnu_pbds_detail___heap_iterator_int_ = __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::end ( LvalueRef::bind(&raw const q ) , ) ;
        'loop_: while __gnu_pbds_detail___heap_iterator_int_::operator_ne(
            LvalueRef::bind(&raw const __begin1),
            LvalueRef::bind(&__end1),
        ) {
            'for_body: {
                let mut v: i32 = *((__gnu_pbds_detail___heap_iterator_int_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32);
                sum += v;
            }
            __gnu_pbds_detail___heap_iterator_int_::operator_inc_5(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    libc:: printf ( c"%zu %zu %d " .as_ptr() as *const libc::c_char ,   __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::size ( LvalueRef::bind(&raw const q ) , )   ,   __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::size ( LvalueRef::bind(&raw const r ) , )   ,   sum   , ) ;
    'loop_: while ! ( __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(&raw const q ) , ) ) { libc:: printf ( c"%d " .as_ptr() as *const libc::c_char ,     * ((__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(&raw const q ) , ) ).as_ptr() as *const i32 )     , ) ;
__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(&raw mut q ) , ) ;
}
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    let mut h : __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ = <__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ >::default() ;
    let _dtor_h = DestroyGuard::new(&raw mut h);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (300) {
            'for_body: {
                {
                    temporary!(__tmp_60: (i64, i32) = ZeroInitialization::zero_init());
                    {
                        let __object = &raw mut h;
                        temporary!(__tmp_60 = (rnd.call() as i64, i));
                        __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::push ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_60 ) , )
                    }
                };
            }
            i.prefix_inc();
        }
    }
    let mut last: i64 = -1_i32 as i64;
    let mut ok: bool = true;
    'loop_: while ! ( __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::empty ( LvalueRef::bind(&raw const h ) , ) ) { ok = ( ( ok as i32 ) & ( (   ( (  * ((__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(&raw const h ) , ) ).as_ptr() as *const (i64, i32) )   ).0 ) >= ( last )   ) as i32 ) ) != 0 ;
last = (  * ((__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::top ( LvalueRef::bind(&raw const h ) , ) ).as_ptr() as *const (i64, i32) )   ).0 ;
__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::pop ( LvalueRef::bind(&raw mut h ) , ) ;
}
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, ok as i32);
    object!(g, __gnu_pbds_gp_hash_table_int__int__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__::constructor_1());
    object!(c, __gnu_pbds_cc_hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char______gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (100) {
            'for_body: {
                {
                    temporary!(__tmp_61: i32 = ZeroInitialization::zero_init());
                    ( * ((  { temporary!(__tmp_61 =   ( i ) % ( 17 )   ); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ :: operator_index ( LvalueRef::bind(&raw mut g . __base ) , LvalueRef ::bind ( & mut __tmp_61 ) , ) }   ).as_ptr() as *mut i32 ) ) += i
                };
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ( * ((  { temporary!(__tmp_62 = std::slice::from_raw_parts( c"x" .as_ptr()  , (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ :: operator_index ( LvalueRef::bind(&raw mut c . __base ) , LvalueRef ::bind ( & mut __tmp_62 ) , ) }   ).as_ptr() as *mut i32 ) ) = 3
    };
    {
        temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_65: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_66: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%zu %d %d %d %zu\n" .as_ptr() as *const libc::c_char ,   __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::size ( LvalueRef::bind(&raw const g . __base ) , )   ,     * ((  { temporary!(__tmp_63 = 3 ); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__ :: operator_index ( LvalueRef::bind(&raw mut g . __base ) , LvalueRef ::bind ( & mut __tmp_63 ) , ) }   ).as_ptr() as *mut i32 )     ,     ( { temporary!(__tmp_64 =   { temporary!(__tmp_65 = 99 ); __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::find_13 ( LvalueRef::bind(&raw mut g . __base ) , LvalueRef ::bind ( & mut __tmp_65 ) , ) }   ); temporary!(__tmp_66 = __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::end_11 ( LvalueRef::bind(&raw mut g . __base ) , ) ); operator_eq_34 ( LvalueRef ::bind ( & mut __tmp_64 ) , LvalueRef ::bind ( & mut __tmp_66 ) , ) } ) as i32     ,     * ((  { temporary!(__tmp_67 = std::slice::from_raw_parts( c"x" .as_ptr()  , (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___ :: operator_index ( LvalueRef::bind(&raw mut c . __base ) , LvalueRef ::bind ( & mut __tmp_67 ) , ) }   ).as_ptr() as *mut i32 )     ,   __gnu_pbds_detail___hash_table_std_basic_string_char___int__std_hash_std_basic_string_char____std_equal_to_std_basic_string_char___::size ( LvalueRef::bind(&raw const c . __base ) , )   , )
    };
    {
        temporary!(__tmp_68: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_68 = 3);
            __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::erase(
                LvalueRef::bind(&raw mut g.__base),
                LvalueRef::bind(&mut __tmp_68),
            )
        }
    };
    let mut tot: i32 = 0;
    {
        let mut __begin1: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::begin_9(
                LvalueRef::bind(&raw mut g.__base),
            );
        let mut __end1: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            __gnu_pbds_detail___hash_table_int__int__std_hash_int___std_equal_to_int__::end_11(
                LvalueRef::bind(&raw mut g.__base),
            );
        'loop_: while {
            let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
                &__begin1;
            operator_ne_35(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let p : *mut (i32, i32) = & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, i32) ) ) ;
                tot += (*p).1;
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, tot);
    object!(hs, __gnu_pbds_gp_hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int_____gnu_pbds_direct_mask_range_hashing_unsigned_long_____gnu_pbds_linear_probe_fn_unsigned_long_____gnu_pbds_hash_standard_resize_policy___gnu_pbds_hash_exponential_size_policy_unsigned_long_____gnu_pbds_hash_load_check_resize_trigger_false__unsigned_long___false__unsigned_long___false__std_allocator_char__::constructor_1());
    {
        temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_hash_iterator_int__true_, bool) =
                ZeroInitialization::zero_init();
            {
                temporary!(__tmp_69 = 4);
                __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::insert ( LvalueRef::bind(&raw mut hs . __base ) , &raw mut __v , LvalueRef ::bind ( & mut __tmp_69 ) , )
            };
        }
    };
    {
        temporary!(__tmp_70: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: (std___cpp2rust_hash_iterator_int__true_, bool) =
                ZeroInitialization::zero_init();
            {
                temporary!(__tmp_70 = 4);
                __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::insert ( LvalueRef::bind(&raw mut hs . __base ) , &raw mut __v , LvalueRef ::bind ( & mut __tmp_70 ) , )
            };
        }
    };
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,   __gnu_pbds_detail___hash_table_int____gnu_pbds_null_type__std_hash_int___std_equal_to_int__::size ( LvalueRef::bind(&raw const hs . __base ) , )   , ) ;
    0
}
pub unsafe fn advance_by_68(
    it: LvalueRef<std___cpp2rust_tree_iterator_int__true_>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = it.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_dec();
    }
    'loop_: while (n) < (0_i64) {
        'for_body: {
            std___cpp2rust_tree_iterator_int__true_::operator_dec_8(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_69(it: LvalueRef<std___cpp2rust_tree_iterator_int__true_>, mut n: i64) {
    let it = it.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
    advance_by_68(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_70(
    mut first: std___cpp2rust_tree_iterator_int__true_,
    mut last: std___cpp2rust_tree_iterator_int__true_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while {
        let _a: *const std___cpp2rust_tree_iterator_int__true_ = &first;
        operator_ne_65(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut first));
    }
    return n;
}
pub unsafe fn distance_66(
    mut first: std___cpp2rust_tree_iterator_int__true_,
    mut last: std___cpp2rust_tree_iterator_int__true_,
) -> isize {
    return distance_between_70(first, last, InputIteratorTag);
}
pub unsafe fn next_67(
    mut it: std___cpp2rust_tree_iterator_int__true_,
    mut n: isize,
) -> std___cpp2rust_tree_iterator_int__true_ {
    advance_69(LvalueRef::bind(&mut it), n as i64);
    return it;
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(i32, i32)>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(i32, i32)>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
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
impl Swappable for __gnu_pbds_detail___tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for __gnu_pbds_detail___tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for __gnu_pbds_detail___tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for __gnu_pbds_detail___tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_greater_std_basic_string_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for __gnu_pbds_detail___tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for __gnu_pbds_detail___tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for __gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_priority_queue_int__std_less_int_____gnu_pbds_pairing_heap_tag__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_priority_queue_std_pair_long__int___std_greater_std_pair_long__int______gnu_pbds_pairing_heap_tag__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_tree_int____gnu_pbds_null_type__std_less_int_____gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_tree_std_basic_string_char___int__std_greater_std_basic_string_char______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_assign is never defined") } }
impl CopyAssignable for __gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("__gnu_pbds_tree_std_pair_int__int_____gnu_pbds_null_type__std_less_std_pair_int__int______gnu_pbds_rb_tree_tag____gnu_pbds_tree_order_statistics_node_update__std_allocator_char__::copy_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __is_set_39);
    std::cell::LazyCell::force(&*&raw const __is_set_40);
    std::cell::LazyCell::force(&*&raw const __is_set_41);
}
