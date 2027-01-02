#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_list_iterator_int__false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__;
        let mut position: std___cpp2rust_list_iterator_int__false_ = (*this).base_;
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
            &raw mut position,
        ));
        return LvalueRef::bind(
            &mut (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> {
        let this =
            this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_int__false__;
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_T__false__ {
    base_: std___cpp2rust_list_iterator_T__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_T__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_T__false__ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = *mut T;
    type Reference = LvalueRef<T>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_T__true__ {
    base_: std___cpp2rust_list_iterator_T__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_T__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_T__true__ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = *const T;
    type Reference = LvalueRef<Const<T>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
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
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
) -> bool {
    let a = a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__;
    let b = b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__;
    return {
        temporary!(__tmp_0: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0 = std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            temporary!(
                __tmp_1 = std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
            operator_ne_2(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
    };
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
pub struct std_greater_int_ {
    __empty: EmptyObject,
}
impl std_greater_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_greater_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) > (*b);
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
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::construct_3(__p);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<T>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_T_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<T>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_T_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_T_>::zero_init()));
            std___cpp2rust_list_node_T_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<T>>>,
    args: RvalueRef<T>,
) -> *mut std___cpp2rust_list_node_T_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<T>;
    let args = args.as_ptr() as *mut T;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_T_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_T_>::zero_init()));
            std___cpp2rust_list_node_T_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_list_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_list_node_std_basic_string_char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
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
}
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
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
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<T>>>,
    mut object: *mut std___cpp2rust_list_node_T_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<T>;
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
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut std___cpp2rust_list_node_std_basic_string_char__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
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
pub unsafe fn __cpp2rust_copied_14(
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
pub unsafe fn __cpp2rust_same_allocator_15(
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
pub unsafe fn __cpp2rust_takes_memory_16(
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
pub unsafe fn __cpp2rust_move_allocator_17(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_equal_18(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_2: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_2 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_3 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        })
    } {
        if !((*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            == (*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_4: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_4 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_5 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        })
    };
}
pub unsafe fn __cpp2rust_less_21(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    let mut i: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_list_iterator_int__true_ =
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_6: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_7: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_6 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_7 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        })
    } {
        if (*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32))
        {
            return true;
        }
        if (*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const j,
        )))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const i,
            )))
            .as_ptr() as *const i32))
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut i));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_8: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &i;
            temporary!(
                __tmp_8 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        }) && ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &j;
            temporary!(
                __tmp_9 =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
        })
    };
}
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
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn construct_3(this: *mut Self) {
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
impl std___cpp2rust_list_node_T_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        T::constructor_1(&raw mut (*this).value, *args);
    }
}
impl std___cpp2rust_list_node_T_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<T>) {
        let args = args.as_ptr() as *mut T;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        T::constructor_3(&raw mut (*this).value, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_list_node_T_ {
    pub __base: std___cpp2rust_list_link,
    pub value: T,
}
impl std___cpp2rust_list_node_T_ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_list_node_T_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_list_node_T_;
        (&raw mut (*this).__base).write((*_a0).__base);
        T::constructor_2(&raw mut (*this).value, LvalueRef::bind(&(*_a0).value));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_list_node_T_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_list_node_T_;
        (&raw mut (*this).__base).write((*_a0).__base);
        T::constructor_3(&raw mut (*this).value, RvalueRef::bind(&mut (*_a0).value));
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = args.as_ptr() as *const Vec<libc::c_char>;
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
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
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
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        let mut old: std___cpp2rust_list_iterator_int__false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_;
        let mut old: std___cpp2rust_list_iterator_int__true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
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
pub struct std___cpp2rust_list_iterator_T__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_T__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_T__false_ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = *mut T;
    type Reference = LvalueRef<T>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_T__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_T__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_T__true_ {
    type DifferenceType = isize;
    type ValueType = T;
    type Pointer = *const T;
    type Reference = LvalueRef<Const<T>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_list_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char___true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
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
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_ {}
impl IteratorTraits
    for std___cpp2rust_list_iterator_std_unique_ptr_int__std_default_delete_int____true_
{
    type DifferenceType = isize;
    type ValueType = std_unique_ptr_int__std_default_delete_int__;
    type Pointer = *const std_unique_ptr_int__std_default_delete_int__;
    type Reference = LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_20(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_23(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_25(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_19(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_26(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut count: usize,
        value: LvalueRef<Const<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let value = value.as_ptr() as *const i32;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_10: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_10 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::insert_51(
                    LvalueRef::bind(__object),
                    _position,
                    count,
                    LvalueRef::bind(value),
                )
            }
        };
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_11: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_11 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(__object),
                    _position,
                    _first,
                    _last,
                )
            }
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_list_int__std_allocator_int__;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_14(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_12: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_12 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn assign_17(
        this: LvalueRef<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        {
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std_list_int__std_allocator_int__::assign_15_const_int_ptr_0(
                LvalueRef::bind(this),
                _first,
                _last,
            )
        };
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::constructor_2(
                &raw mut __v,
                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::constructor_2(
                &raw mut __v,
                std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return (*this).size_;
    }
    pub unsafe fn resize_34(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (count) {
            std_list_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        'loop_: while ((*this).size_) < (count) {
            std_list_int__std_allocator_int__::emplace_back_46(LvalueRef::bind(this));
        }
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*(*this).end_).next, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn back_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_int_,
                __base
            ) as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn push_front_41(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*(*this).end_).next;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_int_ = {
                let _link: *mut std___cpp2rust_list_link = (*(*this).end_).previous;
                std_list_int__std_allocator_int__::__unlink(LvalueRef::bind(this), _link)
            };
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(__object), _node)
        };
    }
    pub unsafe fn insert_50(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        value: RvalueRef<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        return {
            let __object = this;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(__object),
                position.__link_,
                _link,
            )
        };
    }
    pub unsafe fn insert_51(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut count: usize,
        value: LvalueRef<Const<i32>>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (count) > (0_usize) {
            'for_body: {
                {
                    let __object = this;
                    let _link: *mut std___cpp2rust_list_link = base_ptr!(
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this),
                            LvalueRef::bind(value),
                        ),
                        __base
                    )
                        as *mut std___cpp2rust_list_link;
                    std_list_int__std_allocator_int__::__link(
                        LvalueRef::bind(__object),
                        position.__link_,
                        _link,
                    )
                };
            }
            count.prefix_dec();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    pub unsafe fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_int_ =
                std_list_int__std_allocator_int__::__unlink(
                    LvalueRef::bind(this),
                    position.__link_,
                );
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(__object), _node)
        };
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_55(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_14: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_13: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_13,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __tmp_13,
                            LvalueRef::bind(temporary!(
                                __tmp_14 = std_list_int__std_allocator_int__::erase_54(
                                    LvalueRef::bind(this),
                                    first,
                                )
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_,
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) != (other) {
            {
                temporary!(__tmp_15: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_16: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _other: *mut std_list_int__std_allocator_int__ = other;
                    let _first: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_15 = std_list_int__std_allocator_int__::begin_19(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                            )),
                        );
                        __v
                    };
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_16 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::splice_62(
                        LvalueRef::bind(__object),
                        position,
                        LvalueRef::bind(_other),
                        _first,
                        _last,
                    )
                }
            };
        }
    }
    pub unsafe fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut element: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if ((position.__link_) != (element.__link_))
            && ((position.__link_) != ((*element.__link_).next))
        {
            {
                let __object = this;
                let _next: *mut std___cpp2rust_list_link = position.__link_;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__unlink(
                        LvalueRef::bind(&raw mut (*other)),
                        element.__link_,
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
            };
        }
    }
    pub unsafe fn splice_62(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &position;
            operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            return;
        }
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            let mut link: *mut std___cpp2rust_list_link = first.__link_;
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this),
                position.__link_,
                base_ptr!(
                    std_list_int__std_allocator_int__::__unlink(
                        LvalueRef::bind(&raw mut (*other)),
                        link,
                    ),
                    __base
                ) as *mut std___cpp2rust_list_link,
            );
        }
    }
    pub unsafe fn remove(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        object!(
            removed,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(&(*this).allocator_))
        );
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_17: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_17 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_17))
            }
        } {
            let mut current: std___cpp2rust_list_iterator_int__false_ = position;
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            if (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const current,
            )))
            .as_ptr() as *mut i32))
                == (*value)
            {
                {
                    temporary!(__tmp_18: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let __object = &raw mut removed;
                        let _position: std___cpp2rust_list_iterator_int__true_ = {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(temporary!(
                                    __tmp_18 = std_list_int__std_allocator_int__::end_22(
                                        LvalueRef::bind(&raw mut removed),
                                    )
                                )),
                            );
                            __v
                        };
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(__object),
                            _position,
                            LvalueRef::bind(&mut (*this)),
                            {
                                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(&current),
                                );
                                __v
                            },
                        )
                    }
                };
            }
        }
        &(std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const removed)));
        return;
    }
    pub unsafe fn unique(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::unique_67_struct_std_equal_to_int_(
            LvalueRef::bind(this),
            <std_equal_to_int_>::default(),
        );
        return;
    }
    pub unsafe fn sort(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::sort_73_struct_std_less_int_(
            LvalueRef::bind(this),
            <std_less_int_>::default(),
        );
    }
    pub unsafe fn reverse(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*this).end_;
        let mut __do_while = true;
        'loop_: while __do_while || ((link) != ((*this).end_)) {
            __do_while = false;
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            (*link).next = (*link).previous;
            (*link).previous = next;
            link = next;
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_10(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_15(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            swap(
                (&mut (*this).end_).bind_lvalue(),
                (&mut (*other).end_).bind_lvalue(),
            );
            swap(
                ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let mut position: std___cpp2rust_list_iterator_int__false_ =
                std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut (*other)));
            'loop_: while {
                temporary!(__tmp_19: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_19 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                            &raw mut (*other)
                        ),)
                    );
                    operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_19))
                }
            } {
                'for_body: {
                    std_list_int__std_allocator_int__::push_back_45(
                        LvalueRef::bind(this),
                        RvalueRef::bind(
                            &mut (*((std___cpp2rust_list_iterator_int__false_::operator_deref(
                                LvalueRef::bind(&raw const position),
                            ))
                            .as_ptr() as *mut i32)),
                        ),
                    );
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_;
    }
    pub unsafe fn assign_15_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_20: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_20 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_20))
            }) && ((first) != (last))
        } {
            (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)) = *first;
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            first.prefix_inc();
        }
        if (first) == (last) {
            {
                temporary!(__tmp_21: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_21 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::erase_55(
                        LvalueRef::bind(__object),
                        {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&position),
                            );
                            __v
                        },
                        _last,
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_22: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _position: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_22 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                        LvalueRef::bind(__object),
                        _position,
                        first,
                        last,
                    )
                }
            };
        }
    }
    pub unsafe fn emplace_back_46(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75(LvalueRef::bind(this),),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
        };
        return LvalueRef::bind(
            (std_list_int__std_allocator_int__::back_38(LvalueRef::bind(this))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    pub unsafe fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(
                            &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(&raw const first),
                            ))
                            .as_ptr() as *const i32))
                        ),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    pub unsafe fn unique_67_struct_std_equal_to_int_(
        this: LvalueRef<Self>,
        mut pred: std_equal_to_int_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        object!(
            removed,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(&(*this).allocator_))
        );
        if ((*this).size_) != (0_usize) {
            let mut kept: std___cpp2rust_list_iterator_int__false_ =
                std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
            let mut position: std___cpp2rust_list_iterator_int__false_ = kept;
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            'loop_: while {
                temporary!(__tmp_23: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_23 =
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                    );
                    operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_23))
                }
            } {
                let mut current: std___cpp2rust_list_iterator_int__false_ = position;
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
                if {
                    let __object = &raw const pred;
                    let _a: *const i32 =
                        &(*((std___cpp2rust_list_iterator_int__false_::operator_deref(
                            LvalueRef::bind(&raw const kept),
                        ))
                        .as_ptr() as *mut i32));
                    let _b: *const i32 =
                        &(*((std___cpp2rust_list_iterator_int__false_::operator_deref(
                            LvalueRef::bind(&raw const current),
                        ))
                        .as_ptr() as *mut i32));
                    std_equal_to_int_::operator_call(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    {
                        temporary!(__tmp_24: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                        {
                            let __object = &raw mut removed;
                            let _position: std___cpp2rust_list_iterator_int__true_ = {
                                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(temporary!(
                                        __tmp_24 = std_list_int__std_allocator_int__::end_22(
                                            LvalueRef::bind(&raw mut removed),
                                        )
                                    )),
                                );
                                __v
                            };
                            std_list_int__std_allocator_int__::splice_60(
                                LvalueRef::bind(__object),
                                _position,
                                LvalueRef::bind(&mut (*this)),
                                {
                                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                        ZeroInitialization::zero_init();
                                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                        &raw mut __v,
                                        LvalueRef::bind(&current),
                                    );
                                    __v
                                },
                            )
                        }
                    };
                } else {
                    CopyAssignable::copy_assign(
                        (&mut kept).bind_lvalue(),
                        (&mut current).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
        }
        &(std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const removed)));
        return;
    }
    pub unsafe fn merge_70_struct_std_greater_int_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut compare: std_greater_int_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) == (other) {
            return;
        }
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_25: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_25 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_25))
            }) && (!(std_list_int__std_allocator_int__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        } {
            if std_greater_int_::operator_call(
                LvalueRef::bind(&raw const compare),
                LvalueRef::bind(
                    (std_list_int__std_allocator_int__::front_36(LvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut i32,
                ),
                LvalueRef::bind(
                    &(*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                        &raw const position,
                    )))
                    .as_ptr() as *mut i32)),
                ),
            ) {
                {
                    temporary!(__tmp_26: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        let _other: *mut std_list_int__std_allocator_int__ = other;
                        let _element: std___cpp2rust_list_iterator_int__true_ = {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(temporary!(
                                    __tmp_26 = std_list_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut (*other)),
                                    )
                                )),
                            );
                            __v
                        };
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(__object),
                            {
                                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(&position),
                                );
                                __v
                            },
                            LvalueRef::bind(_other),
                            _element,
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        {
            temporary!(__tmp_27: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_27 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(other),
                )
            }
        };
    }
    pub unsafe fn merge_70_struct_std_less_int_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut compare: std_less_int_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) == (other) {
            return;
        }
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_28: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_28 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_28))
            }) && (!(std_list_int__std_allocator_int__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        } {
            if std_less_int_::operator_call(
                LvalueRef::bind(&raw const compare),
                LvalueRef::bind(
                    (std_list_int__std_allocator_int__::front_36(LvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut i32,
                ),
                LvalueRef::bind(
                    &(*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                        &raw const position,
                    )))
                    .as_ptr() as *mut i32)),
                ),
            ) {
                {
                    temporary!(__tmp_29: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        let _other: *mut std_list_int__std_allocator_int__ = other;
                        let _element: std___cpp2rust_list_iterator_int__true_ = {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(temporary!(
                                    __tmp_29 = std_list_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut (*other)),
                                    )
                                )),
                            );
                            __v
                        };
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(__object),
                            {
                                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(&position),
                                );
                                __v
                            },
                            LvalueRef::bind(_other),
                            _element,
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        {
            temporary!(__tmp_30: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_30 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(other),
                )
            }
        };
    }
    pub unsafe fn merge_70_class__lambda_at_std_list_cpp_45_10_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_allocator_int__>,
        mut compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) == (other) {
            return;
        }
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_31: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_31 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_31))
            }) && (!(std_list_int__std_allocator_int__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        } {
            if compare.call(
                *((std_list_int__std_allocator_int__::front_36(LvalueRef::bind(&raw mut (*other))))
                    .as_ptr() as *mut i32),
                *((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const position,
                )))
                .as_ptr() as *mut i32),
            ) {
                {
                    temporary!(__tmp_32: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        let _other: *mut std_list_int__std_allocator_int__ = other;
                        let _element: std___cpp2rust_list_iterator_int__true_ = {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(temporary!(
                                    __tmp_32 = std_list_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut (*other)),
                                    )
                                )),
                            );
                            __v
                        };
                        std_list_int__std_allocator_int__::splice_60(
                            LvalueRef::bind(__object),
                            {
                                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(&position),
                                );
                                __v
                            },
                            LvalueRef::bind(_other),
                            _element,
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        {
            temporary!(__tmp_33: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_33 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(other),
                )
            }
        };
    }
    pub unsafe fn sort_73_class__lambda_at_std_list_cpp_45_10_(
        this: LvalueRef<Self>,
        mut compare: FnPtr<fn(i32, i32) -> bool>,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        if ((*this).size_) < (2_usize) {
            return;
        }
        object!(
            half,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(&(*this).allocator_))
        );
        let mut middle: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        {
            let mut i: usize = ((*this).size_).wrapping_div(2_usize);
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        &raw mut middle,
                    ));
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_34: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_35: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut half;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_34 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut half
                            ),)
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_int__std_allocator_int__ = &mut (*this);
                let _last: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_35 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                    {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&middle),
                        );
                        __v
                    },
                    _last,
                )
            }
        };
        let mut rest: Rest_27 = Rest_27 {
            self_: &mut (*this),
            half: &mut half,
        };
        let _dtor_rest = DestroyGuard::new(&raw mut rest);
        std_list_int__std_allocator_int__::sort_73_class__lambda_at_std_list_cpp_45_10_(
            LvalueRef::bind(this),
            compare.copy_from(),
        );
        std_list_int__std_allocator_int__::sort_73_class__lambda_at_std_list_cpp_45_10_(
            LvalueRef::bind(&raw mut half),
            compare.copy_from(),
        );
        std_list_int__std_allocator_int__::merge_70_class__lambda_at_std_list_cpp_45_10_(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut half),
            compare.copy_from(),
        );
    }
    pub unsafe fn sort_73_struct_std_less_int_(this: LvalueRef<Self>, mut compare: std_less_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        if ((*this).size_) < (2_usize) {
            return;
        }
        object!(
            half,
            std_list_int__std_allocator_int__::constructor_2(LvalueRef::bind(&(*this).allocator_))
        );
        let mut middle: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        {
            let mut i: usize = ((*this).size_).wrapping_div(2_usize);
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        &raw mut middle,
                    ));
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_37: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_38: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut half;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_37 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut half
                            ),)
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_int__std_allocator_int__ = &mut (*this);
                let _last: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_38 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::splice_62(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                    {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&middle),
                        );
                        __v
                    },
                    _last,
                )
            }
        };
        let mut rest: Rest_28 = Rest_28 {
            self_: &mut (*this),
            half: &mut half,
        };
        let _dtor_rest = DestroyGuard::new(&raw mut rest);
        std_list_int__std_allocator_int__::sort_73_struct_std_less_int_(
            LvalueRef::bind(this),
            compare,
        );
        std_list_int__std_allocator_int__::sort_73_struct_std_less_int_(
            LvalueRef::bind(&raw mut half),
            compare,
        );
        std_list_int__std_allocator_int__::merge_70_struct_std_less_int_(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut half),
            compare,
        );
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_3(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_node_4(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75(this: LvalueRef<Self>) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return __cpp2rust_new_node_5(LvalueRef::bind(&(*this).allocator_));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) != (other) {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_16(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_17(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                swap(
                    (&mut (*this).end_).bind_lvalue(),
                    (&mut (*other).end_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std_list_int__std_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_T__std_allocator_T__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<T>,
}
impl std_list_T__std_allocator_T__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_T__std_allocator_T__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn back_38(this: LvalueRef<Self>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_T_,
                __base
            ) as *mut std___cpp2rust_list_node_T_))
                .value,
        );
    }
    pub unsafe fn push_front_41(this: LvalueRef<Self>, value: RvalueRef<T>) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        let value = value.as_ptr() as *mut T;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*(*this).end_).next;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_T__std_allocator_T__::__new_75_struct_T(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_T__std_allocator_T__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<T>) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        let value = value.as_ptr() as *mut T;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_T__std_allocator_T__::__new_75_struct_T(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_T__std_allocator_T__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_T_ = {
                let _link: *mut std___cpp2rust_list_link = (*(*this).end_).previous;
                std_list_T__std_allocator_T__::__unlink(LvalueRef::bind(this), _link)
            };
            std_list_T__std_allocator_T__::__delete(LvalueRef::bind(__object), _node)
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_T__std_allocator_T__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_T_, __base)
                    as *mut std___cpp2rust_list_node_T_,
            );
            link = next;
        }
        std_list_T__std_allocator_T__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_T_) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        __cpp2rust_delete_11(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_T__false_ {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_T__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_T__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_T_ {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(link, std___cpp2rust_list_node_T_, __base)
            as *mut std___cpp2rust_list_node_T_;
    }
    pub unsafe fn emplace_back_46_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<T> {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        let args = args.as_ptr() as *mut i32;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_T__std_allocator_T__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(args),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_T__std_allocator_T__::__link(LvalueRef::bind(__object), _next, _link)
        };
        return LvalueRef::bind(
            (std_list_T__std_allocator_T__::back_38(LvalueRef::bind(this))).as_ptr() as *mut T,
        );
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_T_ {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_node_6(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75_struct_T(
        this: LvalueRef<Self>,
        args: RvalueRef<T>,
    ) -> *mut std___cpp2rust_list_node_T_ {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        let args = args.as_ptr() as *mut T;
        return __cpp2rust_new_node_7(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
}
impl Destructible for std_list_T__std_allocator_T__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_T__std_allocator_T__;
        std_list_T__std_allocator_T__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
        {
            temporary!(__tmp_40: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_40 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                let _first: *const Vec<libc::c_char> = (*values).begin();
                let _last: *const Vec<libc::c_char> = (*values).end();
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).next,
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_list_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                derived_ptr!(
                    link,
                    std___cpp2rust_list_node_std_basic_string_char__,
                    __base
                ) as *mut std___cpp2rust_list_node_std_basic_string_char__,
            );
            link = next;
        }
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        if (this) != (other) {
            {
                temporary!(__tmp_41: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_42: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _other: *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___  = other ;
                    let _first: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                        let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_41 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
                        __v
                    };
                    let _last: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                        let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_42 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
                        __v
                    };
                    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_62 ( LvalueRef::bind(__object) , position , LvalueRef ::bind ( _other ) , _first , _last , )
                }
            };
        }
    }
    pub unsafe fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
        mut element: std___cpp2rust_list_iterator_std_basic_string_char___true_,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        if ((position.__link_) != (element.__link_))
            && ((position.__link_) != ((*element.__link_).next))
        {
            {
                let __object = this;
                let _next: *mut std___cpp2rust_list_link = position.__link_;
                let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__unlink ( LvalueRef::bind(&raw mut ( * other ) ) , element . __link_ , ) , __base) as *mut std___cpp2rust_list_link   ;
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link(
                    LvalueRef::bind(__object),
                    _next,
                    _link,
                )
            };
        }
    }
    pub unsafe fn splice_62(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
        mut first: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut last: std___cpp2rust_list_iterator_std_basic_string_char___true_,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        if {
            let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___true_ = &position;
            operator_eq_23(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            return;
        }
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___true_ = &first;
            operator_ne_26(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            let mut link: *mut std___cpp2rust_list_link = first.__link_;
            std___cpp2rust_list_iterator_std_basic_string_char___true_::operator_inc_6(
                LvalueRef::bind(&raw mut first),
            );
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link ( LvalueRef::bind(this ) , position . __link_ ,  base_ptr!(std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__unlink ( LvalueRef::bind(&raw mut ( * other ) ) , link , ) , __base) as *mut std___cpp2rust_list_link   , ) ;
        }
    }
    pub unsafe fn sort(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort_73_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(this ) , <std_less_std_basic_string_char__ >::default() , ) ;
    }
    unsafe fn __delete(
        this: LvalueRef<Self>,
        mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        __cpp2rust_delete_12(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                link,
            );
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(
            link,
            std___cpp2rust_list_node_std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_list_node_std_basic_string_char__;
    }
    pub unsafe fn insert_52_const_class_std_basic_string_char__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut first: *const Vec<libc::c_char>,
        mut last: *const Vec<libc::c_char>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_list_link   ;
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    pub unsafe fn merge_70_struct_std_less_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_std_basic_string_char___std_allocator_std_basic_string_char___>,
        mut compare: std_less_std_basic_string_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        if (this) == (other) {
            return;
        }
        let mut position: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                LvalueRef::bind(this),
            );
        'loop_: while {
            temporary!(__tmp_43: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            (   { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___false_  = & position ; temporary!(__tmp_43 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ); operator_ne_25 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_43 ) , ) }   ) && ( ! ( std_list_std_basic_string_char___std_allocator_std_basic_string_char___::empty ( LvalueRef::bind(&raw const ( * other ) ) , ) ) )
        } {
            if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const compare ) , LvalueRef ::bind (  (std_list_std_basic_string_char___std_allocator_std_basic_string_char___::front_36 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_list_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) { { temporary!(__tmp_44: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _other: *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___  = other ; let _element: std___cpp2rust_list_iterator_std_basic_string_char___true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_44 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_60 ( LvalueRef::bind(__object) , { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& position )) ;
__v } , LvalueRef ::bind ( _other ) , _element , ) }   } ;
} else { std___cpp2rust_list_iterator_std_basic_string_char___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
}
        }
        {
            temporary!(__tmp_45: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_45 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(other),
                )
            }
        };
    }
    pub unsafe fn sort_73_struct_std_less_class_std_basic_string_char___(
        this: LvalueRef<Self>,
        mut compare: std_less_std_basic_string_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        if ((*this).size_) < (2_usize) {
            return;
        }
        object!(
            half,
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_2(
                LvalueRef::bind(&(*this).allocator_)
            )
        );
        let mut middle: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                LvalueRef::bind(this),
            );
        {
            let mut i: usize = ((*this).size_).wrapping_div(2_usize);
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
                        LvalueRef::bind(&raw mut middle),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_46: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_47: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut half;
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_46 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut half ) , ) ) )) ;
                    __v
                };
                let _other: *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___  = & mut ( * this ) ;
                let _last: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_47 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_62(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                    {
                        let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&middle),
                        );
                        __v
                    },
                    _last,
                )
            }
        };
        let mut rest: Rest_29 = Rest_29 {
            self_: &mut (*this),
            half: &mut half,
        };
        let _dtor_rest = DestroyGuard::new(&raw mut rest);
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort_73_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(this ) , compare , ) ;
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort_73_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(&raw mut half ) , compare , ) ;
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::merge_70_struct_std_less_class_std_basic_string_char___ ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut half ) , compare , ) ;
    }
    unsafe fn __new_75_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        return __cpp2rust_new_node_8(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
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
} pub unsafe fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . previous , std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___, __base) as *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ ) ) . value ) ;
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
} unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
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
} unsafe fn __new_75_class_std_unique_ptr_int_ ( this: LvalueRef<Self> , args: RvalueRef<std_unique_ptr_int__std_default_delete_int__ >, ) -> *mut std___cpp2rust_list_node_std_unique_ptr_int__std_default_delete_int___ { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; let args =  args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____  ; std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
pub unsafe fn operator_eq_30(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    return ((std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*a))))
        == (std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*b)))))
        && (__cpp2rust_equal_18(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_lt_31(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_list_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_list_int__std_allocator_int__;
    return __cpp2rust_less_21(LvalueRef::bind(a), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_27 {
    pub self_: *mut std_list_int__std_allocator_int__,
    pub half: *mut std_list_int__std_allocator_int__,
}
impl Destructible for Rest_27 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Rest_27;
        {
            temporary!(__tmp_36: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_36 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*(*this).self_)
                            ),)
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_int__std_allocator_int__ = (*this).half;
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_28 {
    pub self_: *mut std_list_int__std_allocator_int__,
    pub half: *mut std_list_int__std_allocator_int__,
}
impl Destructible for Rest_28 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Rest_28;
        {
            temporary!(__tmp_39: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_39 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*(*this).self_)
                            ),)
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_int__std_allocator_int__ = (*this).half;
                std_list_int__std_allocator_int__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_29 {
    pub self_: *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
    pub half: *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
}
impl Destructible for Rest_29 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Rest_29;
        {
            temporary!(__tmp_48: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_48 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut ( * ( * this ) . self_ ) ) , ) ) )) ;
                    __v
                };
                let _other: *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___  = ( * this ) . half ;
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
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
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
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
pub unsafe fn make_unique_32(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn pr_33(l: LvalueRef<Const<std_list_int__std_allocator_int__>>) {
    let l = l.as_ptr() as *const std_list_int__std_allocator_int__;
    {
        let mut __begin0: std___cpp2rust_list_iterator_int__true_ =
            std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*l)));
        let mut __end0: std___cpp2rust_list_iterator_int__true_ =
            std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*l)));
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &__begin0;
            operator_ne_19(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        } {
            'for_body: {
                let x: *const i32 = &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin0),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, *x);
            }
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin0,
            ));
        }
    }
    libc::printf(
        c"(%zu)\n".as_ptr() as *const libc::c_char,
        std_list_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*l))),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        libc::printf(c"+%d ".as_ptr() as *const libc::c_char, v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<T>>) {
        let o = o.as_ptr() as *const T;
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"c%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<T>) {
        let o = o.as_ptr() as *mut T;
        (&raw mut (*this).v).write((*o).v);
        (*o).v = -1_i32;
        libc::printf(c"m%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
}
impl Destructible for T {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut T;
        libc::printf(c"-%d ".as_ptr() as *const libc::c_char, (*this).v);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_50: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_49: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_list_int__std_allocator_int__::constructor_6(
            l,
            ParameterObject::bind(temporary!(
                __tmp_49 =
                    CxxInitializerList::new(temporary!(__tmp_50 = [5, 3, 9, 3,]) as *const i32, 4)
            )),
            LvalueRef::bind(temporary!(__tmp_51 = CxxAllocator::zero_init())),
        )
    });
    {
        temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_52 = 1);
            std_list_int__std_allocator_int__::push_front_41(
                LvalueRef::bind(&raw mut l),
                RvalueRef::bind(&mut __tmp_52),
            )
        }
    };
    {
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_53 = 7);
            std_list_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(&raw mut l),
                RvalueRef::bind(&mut __tmp_53),
            )
        }
    };
    pr_33(LvalueRef::bind(&l));
    std_list_int__std_allocator_int__::sort(LvalueRef::bind(&raw mut l));
    pr_33(LvalueRef::bind(&l));
    std_list_int__std_allocator_int__::reverse(LvalueRef::bind(&raw mut l));
    pr_33(LvalueRef::bind(&l));
    {
        temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_54 = 3);
            std_list_int__std_allocator_int__::remove(
                LvalueRef::bind(&raw mut l),
                LvalueRef::bind(&mut __tmp_54),
            )
        }
    };
    pr_33(LvalueRef::bind(&l));
    object!(it, std___cpp2rust_list_iterator_int__false_, |it| {
        temporary!(__tmp_56: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_57: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_58: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        match (temporary!(__tmp_56 = 7) as *const i32,) {
            (__tmp_55,) => {
                let __it = (temporary!(
                    __tmp_57 =
                        std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut l),)
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_58 =
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut l),)
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*__tmp_55)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct(it, (__it.bind_rvalue(),));
            }
        }
    });
    {
        temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
        {
            let __object = &raw mut l;
            temporary!(__tmp_59 = 100);
            std_list_int__std_allocator_int__::insert_50(
                LvalueRef::bind(__object),
                {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(&it),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_59),
            )
        }
    };
    MoveAssignable::move_assign(
        (&mut it).bind_lvalue(),
        (&mut (std_list_int__std_allocator_int__::erase_54(LvalueRef::bind(&raw mut l), {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(&it),
            );
            __v
        })))
            .bind_rvalue(),
    )
    .as_ptr();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        *((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(&raw const it)))
            .as_ptr() as *mut i32),
    );
    pr_33(LvalueRef::bind(&l));
    object!(m, std_list_int__std_allocator_int__, |m| {
        temporary!(__tmp_60: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_61: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_list_int__std_allocator_int__::constructor_4(
            m,
            3_usize,
            LvalueRef::bind(temporary!(__tmp_60 = 4)),
            LvalueRef::bind(temporary!(__tmp_61 = CxxAllocator::zero_init())),
        )
    });
    {
        temporary!(__tmp_62: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut l;
            let _position: std___cpp2rust_list_iterator_int__true_ = {
                let mut __v: std___cpp2rust_list_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_62 = next_34(
                            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                &raw mut l
                            ),),
                            1_isize,
                        )
                    )),
                );
                __v
            };
            std_list_int__std_allocator_int__::splice_58(
                LvalueRef::bind(__object),
                _position,
                LvalueRef::bind(&mut m),
            )
        }
    };
    pr_33(LvalueRef::bind(&l));
    pr_33(LvalueRef::bind(&m));
    std_list_int__std_allocator_int__::unique(LvalueRef::bind(&raw mut l));
    pr_33(LvalueRef::bind(&l));
    {
        temporary!(__tmp_64: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_63: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_63 = CxxInitializerList::new(temporary!(__tmp_64 = [2, 1,]) as *const i32, 2)
            );
            std_list_int__std_allocator_int__::assign_17(
                LvalueRef::bind(&raw mut m),
                ParameterObject::bind(&mut __tmp_63),
            )
        }
    };
    std_list_int__std_allocator_int__::sort_73_class__lambda_at_std_list_cpp_45_10_(
        LvalueRef::bind(&raw mut l),
        FnPtr::<fn(i32, i32) -> bool>::new(|mut a: i32, mut b: i32| -> bool {
            unsafe {
                return (a) > (b);
            }
        }),
    );
    std_list_int__std_allocator_int__::merge_70_struct_std_greater_int_(
        LvalueRef::bind(&raw mut m),
        LvalueRef::bind(&mut l),
        <std_greater_int_>::default(),
    );
    pr_33(LvalueRef::bind(&m));
    object!(
        n,
        std_list_int__std_allocator_int__::constructor_7(LvalueRef::bind(&m))
    );
    std_list_int__std_allocator_int__::resize_34(LvalueRef::bind(&raw mut n), 2_usize);
    libc::printf(
        c"%d%d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_list_int__std_allocator_int__ = &n;
            operator_eq_30(LvalueRef::bind(_a), LvalueRef::bind(&m))
        }) as i32,
        ({
            let _a: *const std_list_int__std_allocator_int__ = &n;
            operator_lt_31(LvalueRef::bind(_a), LvalueRef::bind(&m))
        }) as i32,
        *((std_list_int__std_allocator_int__::front_36(LvalueRef::bind(&raw mut n))).as_ptr()
            as *mut i32),
        *((std_list_int__std_allocator_int__::back_38(LvalueRef::bind(&raw mut n))).as_ptr()
            as *mut i32),
    );
    {
        let mut i: std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ =
            std_list_int__std_allocator_int__::rbegin_25(LvalueRef::bind(&raw mut m));
        'loop_: while {
            temporary!(__tmp_65: std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ = ZeroInitialization::zero_init());
            {
                let _a: *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ = &i;
                temporary!(
                    __tmp_65 =
                        std_list_int__std_allocator_int__::rend_28(LvalueRef::bind(&raw mut m),)
                );
                operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_65))
            }
        } {
            'for_body: {
                libc:: printf ( c"%d " .as_ptr() as *const libc::c_char ,     * ((std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *mut i32 )     , ) ;
            }
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::operator_inc_8(
                LvalueRef::bind(&raw mut i),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        object!(t, std_list_T__std_allocator_T__::constructor_1());
        {
            temporary!(__tmp_66: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_66 = 1);
                std_list_T__std_allocator_T__::emplace_back_46_int(
                    LvalueRef::bind(&raw mut t),
                    RvalueRef::bind(&mut __tmp_66),
                )
            }
        };
        {
            temporary!(__tmp_67: T = ZeroInitialization::zero_init());
            {
                let __object = &raw mut t;
                temporary!(__tmp_67, T::constructor_1(&raw mut __tmp_67, 2));
                std_list_T__std_allocator_T__::push_back_45(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_67),
                )
            }
        };
        {
            temporary!(__tmp_68: T = ZeroInitialization::zero_init());
            {
                let __object = &raw mut t;
                temporary!(__tmp_68, T::constructor_1(&raw mut __tmp_68, 3));
                std_list_T__std_allocator_T__::push_front_41(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(&mut __tmp_68),
                )
            }
        };
        std_list_T__std_allocator_T__::pop_back(LvalueRef::bind(&raw mut t));
        libc::printf(c"\n".as_ptr() as *const libc::c_char);
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        s,
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
        |s| {
            temporary!(__tmp_70: [ Vec<libc::c_char> ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_69: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_71: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_6(
                s,
                ParameterObject::bind(temporary!(
                    __tmp_69 = CxxInitializerList::new(
                        temporary!(
                            __tmp_70 = [
                                std::slice::from_raw_parts(
                                    c"b".as_ptr(),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"a".as_ptr(),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>,
                        2
                    )
                )),
                LvalueRef::bind(temporary!(__tmp_71 = CxxAllocator::zero_init())),
            )
        }
    );
    std_list_std_basic_string_char___std_allocator_std_basic_string_char___::sort(LvalueRef::bind(
        &raw mut s,
    ));
    {
        let mut __begin1: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                LvalueRef::bind(&raw mut s),
            );
        let mut __end1: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22(
                LvalueRef::bind(&raw mut s),
            );
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___false_ = &__begin1;
            operator_ne_25(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let x : *mut Vec<libc::c_char> = & mut ( * ((std___cpp2rust_list_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*x).as_ptr());
            }
            std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    object!(u, std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::constructor_1());
    {
        temporary!(__tmp_73: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_72: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut u;
            temporary!(__tmp_72, {
                temporary!(__tmp_73 = 5);
                make_unique_32(&raw mut __tmp_72, RvalueRef::bind(&mut __tmp_73))
            });
            std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::push_back_45 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_72 ) , )
        }
    };
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::back_38 ( LvalueRef::bind(&raw mut u ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) , ) ).as_ptr() as *mut i32 )     ,     ( { let _first: std___cpp2rust_list_iterator_std_basic_string_char___false_  = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(&raw mut s ) , ) ; let _last: std___cpp2rust_list_iterator_std_basic_string_char___false_  = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut s ) , ) ; distance_35 ( _first , _last , ) } ) as i32     , ) ;
    assign!(n = RvalueRef(m));
    pr_33(LvalueRef::bind(&n));
    pr_33(LvalueRef::bind(&m));
    return 0;
}
pub unsafe fn advance_by_36(
    it: LvalueRef<std___cpp2rust_list_iterator_int__false_>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = it.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_dec();
    }
    'loop_: while (n) < (0_i64) {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_37(it: LvalueRef<std___cpp2rust_list_iterator_int__false_>, mut n: i64) {
    let it = it.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
    advance_by_36(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_38(
    mut first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    mut last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while {
        let _a: *const std___cpp2rust_list_iterator_std_basic_string_char___false_ = &first;
        operator_ne_25(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut first),
        );
    }
    return n;
}
pub unsafe fn distance_35(
    mut first: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    mut last: std___cpp2rust_list_iterator_std_basic_string_char___false_,
) -> isize {
    return distance_between_38(first, last, InputIteratorTag);
}
pub unsafe fn next_34(
    mut it: std___cpp2rust_list_iterator_int__false_,
    mut n: isize,
) -> std___cpp2rust_list_iterator_int__false_ {
    advance_37(LvalueRef::bind(&mut it), n as i64);
    return it;
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_int__false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_24(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_int__false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_list_T__std_allocator_T__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_T__std_allocator_T__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_T__std_allocator_T__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_T__std_allocator_T__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
