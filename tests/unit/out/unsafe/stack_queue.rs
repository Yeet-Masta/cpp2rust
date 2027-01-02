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
pub struct std_less_N_ {
    __empty: EmptyObject,
}
impl std_less_N_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<N>>,
        b: LvalueRef<Const<N>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_N_;
        let a = a.as_ptr() as *const N;
        let b = b.as_ptr() as *const N;
        return N::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return Box::leak(Box::new(std::mem::replace(&mut (*args), vec![0])))
            as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: *const [libc::c_char; 2],
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return Box::leak(Box::new({
            let mut __tmp_0 = { (*args).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_0,
                (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
            )
            .to_vec()
        })) as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return __cpp2rust_new_node_0(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return __cpp2rust_new_node_1(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_9(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: *const [libc::c_char; 2],
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return __cpp2rust_new_node_2(LvalueRef::bind(allocator), args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_4(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return __cpp2rust_new_node_5(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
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
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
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
pub unsafe fn __cpp2rust_delete_14(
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
pub unsafe fn __cpp2rust_copied_15(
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
pub unsafe fn __cpp2rust_copied_16(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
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
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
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
pub unsafe fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let other = other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_23(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_24(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_25(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let other = other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {}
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
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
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
pub unsafe fn operator_eq_27(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_28(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_29(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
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
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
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
        __cpp2rust_copied_15(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_1: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_1 =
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
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).end_ = Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link;
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(&raw mut (*other)));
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
            operator_ne_28(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_3: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_2: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_2,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __tmp_2,
                            LvalueRef::bind(temporary!(
                                __tmp_3 = std_list_int__std_allocator_int__::erase_54(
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
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_14(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
                temporary!(__tmp_4: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_4 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                            &raw mut (*other)
                        ),)
                    );
                    operator_ne_29(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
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
    pub unsafe fn assign_15_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_5: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_5 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_29(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
            }) && ({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
                operator_ne_28(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        } {
            (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)) = *((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32);
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        if {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_27(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_6: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_6 = std_list_int__std_allocator_int__::end_22(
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
                temporary!(__tmp_7: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _position: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_7 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _position , first , last , )
                }
            };
        }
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
            operator_ne_28(LvalueRef::bind(_a), LvalueRef::bind(&last))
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
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_node_3(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_6(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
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
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *const std_list_int__std_allocator_int__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_23(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_25(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::assign_15_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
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
                __cpp2rust_takes_memory_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_21(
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut Vec<libc::c_char>,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char___false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut Vec<libc::c_char>,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char___true_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char___true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_30(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_31(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_32(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_33(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___false_;
    return ((*a).__position_) != ((*b).__position_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_15(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) {
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut i32 = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let _value: *mut i32 = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_12(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_int__std_allocator_int__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_int__false_ =
                    std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                        &raw mut (*other),
                    ));
                'loop_: while {
                    temporary!(__tmp_8: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &position;
                        temporary!(
                            __tmp_8 = std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*other)
                            ),)
                        );
                        operator_ne_31(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
                    }
                } {
                    'for_body: {
                        std_deque_int__std_allocator_int__::push_back_46(
                            LvalueRef::bind(this),
                            RvalueRef::bind(
                                &mut (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(&raw const position),
                                ))
                                .as_ptr() as *mut i32)),
                            ),
                        );
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        &raw mut position,
                    ));
                }
            }
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
                operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut i32)) = *((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_47_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut i32,
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_element_7(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_10(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first,
                    )))
                    .as_ptr() as *const i32)),
                ),
            );
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_23(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_25(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if (this) != (other) {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_21(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_int__std_allocator_int__::__take(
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
pub struct std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<
            Const<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_16(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_std_basic_string_char___true_ =
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::begin_20(
                    LvalueRef::bind(&raw const (*other)),
                );
            let _last: std___cpp2rust_deque_iterator_std_basic_string_char___true_ =
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::end_23(
                    LvalueRef::bind(&raw const (*other)),
                );
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let other = other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let _index: usize = (*this).size_;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let _index: usize = (*this).size_;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__const_iterator ( LvalueRef::bind(this ) , _index , )
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return (*this).size_;
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef ::bind ( & mut ( * ((  { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , _i , ) }   ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<Vec<libc::c_char>>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*this).size_.prefix_dec();
        {
            let _value: *mut Vec<libc::c_char> = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        {
            let _value: *mut Vec<libc::c_char> = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_front(
                LvalueRef::bind(this),
            );
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        __cpp2rust_delete_13(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if {
            let _a: *const CxxAllocator<Vec<libc::c_char>> = &(*this).allocator_;
            let _b: *const CxxAllocator<Vec<libc::c_char>> = &(*other).allocator_;
            __cpp2rust_same_allocator_18(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position : std___cpp2rust_deque_iterator_std_basic_string_char___false_ = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
                'loop_: while {
                    temporary!(__tmp_9: std___cpp2rust_deque_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char___false_  = & position ;
                        temporary!(__tmp_9 = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) );
                        operator_ne_33(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
                    }
                } {
                    'for_body: {
                        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::push_back_46 ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
                    }
                    std___cpp2rust_deque_iterator_std_basic_string_char___false_::operator_inc_7(
                        LvalueRef::bind(&raw mut position),
                    );
                }
            }
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char___true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_basic_string_char___true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut Vec<libc::c_char> = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut Vec<libc::c_char>]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Vec<libc::c_char>>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
            LvalueRef::bind(this),
        );
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
        mut last: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
    ) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char___true_ = &first;
                operator_ne_32(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            match ( ((std___cpp2rust_deque_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char>  ,  ((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_10, __tmp_11,) => { {( * __tmp_11 ) =  (  * __tmp_10   ).clone()  ;
} } } ;
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_std_basic_string_char___true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back(
                LvalueRef::bind(this),
            );
        }
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_47_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_const_char__ref_arr2arr ( LvalueRef::bind(this ) , args , ) ;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
        return LvalueRef::bind(
            (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::back_43(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    unsafe fn __new_63_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        return __cpp2rust_new_element_8(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return __cpp2rust_new_element_9(LvalueRef::bind(&(*this).allocator_), args);
    }
    unsafe fn __new_63_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        return __cpp2rust_new_element_11(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
        mut last: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
    ) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char___true_ = &first;
            operator_ne_32(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
            std___cpp2rust_deque_iterator_std_basic_string_char___true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
    }
}
impl Destructible for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Vec<libc::c_char>>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
        >,
    ) -> LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<Vec<libc::c_char>> = &(*this).allocator_;
                let _b: *const CxxAllocator<Vec<libc::c_char>> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_24(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                    LvalueRef::bind(this),
                );
            }
            ({
                let _allocator: *mut CxxAllocator<Vec<libc::c_char>> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<Vec<libc::c_char>> = &(*other).allocator_;
                __cpp2rust_copy_allocator_26(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_std_basic_string_char___true_  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                let _last: std___cpp2rust_deque_iterator_std_basic_string_char___true_  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::assign_15_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) -> LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let other = other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if (this) != (other) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(this),
            );
            if {
                let _a: *const CxxAllocator<Vec<libc::c_char>> = &(*this).allocator_;
                let _b: *const CxxAllocator<Vec<libc::c_char>> = &(*other).allocator_;
                __cpp2rust_takes_memory_20(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<Vec<libc::c_char>> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<Vec<libc::c_char>> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_22(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__take(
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_int__std_deque_int__std_allocator_int___ {
    c: std_deque_int__std_allocator_int__,
}
impl std_queue_int__std_deque_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_int__std_allocator_int__::constructor_1(&raw mut (*this).c);
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
        return std_deque_int__std_allocator_int__::empty(LvalueRef::bind(&raw const (*this).c));
    }
    pub unsafe fn front_11(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        return LvalueRef::bind(
            (std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut (*this).c)))
                .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn push_16(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        let value = value.as_ptr() as *mut i32;
        std_deque_int__std_allocator_int__::push_back_46(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(&raw mut (*this).c));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::constructor_7(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_queue_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        std_deque_int__std_allocator_int__::constructor_9(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
    }
    pub unsafe fn emplace_17_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___;
        let args = args.as_ptr() as *mut i32;
        return LvalueRef::bind(
            (std_deque_int__std_allocator_int__::emplace_back_47_int(
                LvalueRef::bind(&raw mut (*this).c),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__ {
    c: CxxVector<i32>,
    comp: std_less_int_,
}
impl std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c, ());
        (&raw mut (*this).comp).write(<std_less_int_>::default());
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__;
        return ((*this).c).empty();
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__;
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_17(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__;
        let value = value.as_ptr() as *const i32;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), *value);
        {
            temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_12 = ((*this).c).begin());
                temporary!(__tmp_13 = ((*this).c).end());
                let _comp: std_less_int_ = (*this).comp;
                push_heap_34(
                    ParameterObject::bind(&mut __tmp_12),
                    ParameterObject::bind(&mut __tmp_13),
                    _comp,
                )
            }
        };
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__;
        {
            temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_14 = ((*this).c).begin());
                temporary!(__tmp_15 = ((*this).c).end());
                let _comp: std_less_int_ = (*this).comp;
                pop_heap_35(
                    ParameterObject::bind(&mut __tmp_14),
                    ParameterObject::bind(&mut __tmp_15),
                    _comp,
                )
            }
        };
        CxxVector::pop_back((&mut (*this).c).bind_lvalue());
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        _a0: RvalueRef<std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__;
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__ {
    c: CxxVector<i32>,
    comp: std_greater_int_,
}
impl std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c, ());
        (&raw mut (*this).comp).write(<std_greater_int_>::default());
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__  ;
        return ((*this).c).empty();
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =  this.as_ptr() as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__  ;
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_17(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__;
        let value = value.as_ptr() as *const i32;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), *value);
        {
            temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_16 = ((*this).c).begin());
                temporary!(__tmp_17 = ((*this).c).end());
                let _comp: std_greater_int_ = (*this).comp;
                push_heap_36(
                    ParameterObject::bind(&mut __tmp_16),
                    ParameterObject::bind(&mut __tmp_17),
                    _comp,
                )
            }
        };
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__;
        {
            temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_18 = ((*this).c).begin());
                temporary!(__tmp_19 = ((*this).c).end());
                let _comp: std_greater_int_ = (*this).comp;
                pop_heap_37(
                    ParameterObject::bind(&mut __tmp_18),
                    ParameterObject::bind(&mut __tmp_19),
                    _comp,
                )
            }
        };
        CxxVector::pop_back((&mut (*this).c).bind_lvalue());
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        _a0: RvalueRef<
            std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__;
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__ {
    c: CxxVector<N>,
    comp: std_less_N_,
}
impl std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c, ());
        (&raw mut (*this).comp).write(<std_less_N_>::default());
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<N>> {
        let this = this.as_ptr()
            as *const std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__;
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_18(this: LvalueRef<Self>, value: RvalueRef<N>) {
        let this = this.as_ptr()
            as *mut std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__;
        let value = value.as_ptr() as *mut N;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), (value).bind_rvalue());
        {
            temporary!(__tmp_20: RandomAccessIterator<N> = ZeroInitialization::zero_init());
            temporary!(__tmp_21: RandomAccessIterator<N> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_20 = ((*this).c).begin());
                temporary!(__tmp_21 = ((*this).c).end());
                let _comp: std_less_N_ = (*this).comp;
                push_heap_38(
                    ParameterObject::bind(&mut __tmp_20),
                    ParameterObject::bind(&mut __tmp_21),
                    _comp,
                )
            }
        };
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        _a0: RvalueRef<std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__;
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__
{
    c: CxxVector<(i32, i32)>,
    comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
}
impl std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ { pub unsafe fn constructor_2(this: *mut Self, compare: LvalueRef<Const<FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool > >>, ) { let compare =  compare.as_ptr() as *const FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  ; Constructor::construct( &raw mut (*this).c , ()) ;
(&raw mut (*this).comp).write(( * compare ) .copy_from() ); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__  ; return (( * this ) . c ).empty() ;
} pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(i32, i32) >> { let this =  this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__  ; return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<(i32, i32) >, ) { let this =  this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__  ; let value =  value.as_ptr() as *mut (i32, i32)  ; CxxVector::push_back((& mut ( * this ) . c ).bind_lvalue(), (value ).bind_rvalue()) ;
{ temporary!(__tmp_22: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_23: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());  { temporary!(__tmp_22 = (( * this ) . c ).begin() ); temporary!(__tmp_23 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  = ( * this ) . comp .copy_from() ; push_heap_39 ( ParameterObject::bind(& mut __tmp_22) , ParameterObject::bind(& mut __tmp_23) , _comp , ) }   } ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__  ; { temporary!(__tmp_24: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_25: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());  { temporary!(__tmp_24 = (( * this ) . c ).begin() ); temporary!(__tmp_25 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  = ( * this ) . comp .copy_from() ; pop_heap_40 ( ParameterObject::bind(& mut __tmp_24) , ParameterObject::bind(& mut __tmp_25) , _comp , ) }   } ;
CxxVector::pop_back((& mut ( * this ) . c ).bind_lvalue()) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__  ; Constructor::construct( &raw mut (*this).c , ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
(&raw mut (*this).comp).write(( * _a0 ) . comp .move_from() ); } pub unsafe fn emplace_19_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; &mut *CxxVector::emplace_back((& mut ( * this ) . c ).bind_lvalue(), (<RvalueRef<i32 >>::bind(args_0 ),<RvalueRef<i32 >>::bind(args_1 ),)) ;
{ temporary!(__tmp_26: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_27: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());  { temporary!(__tmp_26 = (( * this ) . c ).begin() ); temporary!(__tmp_27 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  = ( * this ) . comp .copy_from() ; push_heap_39 ( ParameterObject::bind(& mut __tmp_26) , ParameterObject::bind(& mut __tmp_27) , _comp , ) }   } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____
{
    c: std_deque_std_basic_string_char___std_allocator_std_basic_string_char___,
}
impl std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_1(&raw mut (*this).c) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; return std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::size ( LvalueRef::bind(&raw const ( * this ) . c ) , ) ;
} pub unsafe fn top_11 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind (  (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::back_43 ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} pub unsafe fn push_14 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::push_back_46 ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( value ) , ) ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, _a0: LvalueRef<Const<std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_7(&raw mut (*this).c, LvalueRef::bind(& ( * _a0 ) . c )) ;
} pub unsafe fn constructor_11(this: *mut Self, _a0: RvalueRef<std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_9(&raw mut (*this).c, RvalueRef::bind(& mut ( * _a0 ) . c )) ;
} pub unsafe fn emplace_15_const_char__ref_arr2arr ( this: LvalueRef<Self> , args : *const [ libc::c_char ; 2] , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind (  (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::emplace_back_47_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut ( * this ) . c ) , args , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_int__std_list_int__std_allocator_int___ {
    c: std_list_int__std_allocator_int__,
}
impl std_stack_int__std_list_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_list_int__std_allocator_int__::constructor_1(&raw mut (*this).c);
    }
    pub unsafe fn top_11(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_stack_int__std_list_int__std_allocator_int___;
        return LvalueRef::bind(
            (std_list_int__std_allocator_int__::back_38(LvalueRef::bind(&raw mut (*this).c)))
                .as_ptr() as *mut i32,
        );
    }
    pub unsafe fn push_14(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_stack_int__std_list_int__std_allocator_int___;
        let value = value.as_ptr() as *mut i32;
        std_list_int__std_allocator_int__::push_back_45(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        _a0: LvalueRef<Const<std_stack_int__std_list_int__std_allocator_int___>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_stack_int__std_list_int__std_allocator_int___;
        std_list_int__std_allocator_int__::constructor_7(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_stack_int__std_list_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_stack_int__std_list_int__std_allocator_int___;
        std_list_int__std_allocator_int__::constructor_9(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_int__std_vector_int__std_allocator_int___ {
    c: CxxVector<i32>,
}
impl std_stack_int__std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c, ());
    }
    pub unsafe fn top_11(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_stack_int__std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut *((*this).c).back());
    }
    pub unsafe fn push_14(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_stack_int__std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *mut i32;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), *value);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_stack_int__std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_stack_int__std_vector_int__std_allocator_int___;
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct N {
    pub d: i32,
    pub n: Vec<libc::c_char>,
}
impl N {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<N>>) -> bool {
        let this = this.as_ptr() as *const N;
        let o = o.as_ptr() as *const N;
        return ((*this).d) < ((*o).d);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<N>) {
        let _a0 = _a0.as_ptr() as *mut N;
        (&raw mut (*this).d).write((*_a0).d);
        (&raw mut (*this).n).write(std::mem::replace(&mut (*_a0).n, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).d).write(0_i32);
        (&raw mut (*this).n).write(vec![0]);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        q,
        std_queue_int__std_deque_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_28 = 1);
            std_queue_int__std_deque_int__std_allocator_int___::push_16(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_28),
            )
        }
    };
    {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_29 = 2);
            std_queue_int__std_deque_int__std_allocator_int___::push_16(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_29),
            )
        }
    };
    {
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_30 = 3);
            std_queue_int__std_deque_int__std_allocator_int___::emplace_17_int(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_30),
            )
        }
    };
    'loop_: while !(std_queue_int__std_deque_int__std_allocator_int___::empty(LvalueRef::bind(
        &raw const q,
    ))) {
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            *((std_queue_int__std_deque_int__std_allocator_int___::front_11(LvalueRef::bind(
                &raw mut q,
            )))
            .as_ptr() as *mut i32),
        );
        std_queue_int__std_deque_int__std_allocator_int___::pop(LvalueRef::bind(&raw mut q));
    }
    object!(s, std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1());
    {
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_31 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::push_14 ( LvalueRef::bind(&raw mut s ) , RvalueRef ::bind ( & mut __tmp_31 ) , )
        }
    };
    std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::emplace_15_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut s ) , & std::mem::transmute(*b"b\0") , ) ;
    match ( ((std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::top_11 ( LvalueRef::bind(&raw mut s ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char>  ,) { (__tmp_32,) => { {let __s = ::std::slice::from_raw_parts( c"x" .as_ptr()  , libc::strlen( c"x" .as_ptr()  )).to_vec(); (  * __tmp_32   ).append_chars(&__s);} } } ;
    'loop_: while   std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::size ( LvalueRef::bind(&raw const s ) , ) != 0   { libc:: printf ( c"%s " .as_ptr() as *const libc::c_char ,   (  * ((std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::top_11 ( LvalueRef::bind(&raw mut s ) , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   , ) ;
std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::pop ( LvalueRef::bind(&raw mut s ) , ) ;
}
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        p,
        std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::constructor_1(
        )
    );
    {
        temporary!(__tmp_34: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_33: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_33 =
                CxxInitializerList::new(temporary!(__tmp_34 = [3, 9, 1, 7,]) as *const i32, 4)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::push_17(
                LvalueRef::bind(&raw mut p),
                LvalueRef::bind(&x),
            );
        }
    }
    'loop_: while
        !(std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::empty(
            LvalueRef::bind(&raw const p),
        ))
    {
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            *((std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::top(
                LvalueRef::bind(&raw const p),
            ))
            .as_ptr() as *const i32),
        );
        std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::pop(
            LvalueRef::bind(&raw mut p),
        );
    }
    object!(g, std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::constructor_1());
    {
        temporary!(__tmp_36: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_35: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_35 =
                CxxInitializerList::new(temporary!(__tmp_36 = [3, 9, 1, 7,]) as *const i32, 4)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::push_17(
                LvalueRef::bind(&raw mut g),
                LvalueRef::bind(&x),
            );
        }
    }
    'loop_: while
        !(std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::empty(
            LvalueRef::bind(&raw const g),
        ))
    {
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            *((std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::top(
                LvalueRef::bind(&raw const g),
            ))
            .as_ptr() as *const i32),
        );
        std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::pop(
            LvalueRef::bind(&raw mut g),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        pn,
        std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::constructor_1()
    );
    {
        temporary!(__tmp_37: N = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_37 = N {
                    d: 2,
                    n: std::slice::from_raw_parts(
                        c"two".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"two".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                }
            );
            std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::push_18(
                LvalueRef::bind(&raw mut pn),
                RvalueRef::bind(&mut __tmp_37),
            )
        }
    };
    {
        temporary!(__tmp_38: N = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_38 = N {
                    d: 5,
                    n: std::slice::from_raw_parts(
                        c"five".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"five".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                }
            );
            std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::push_18(
                LvalueRef::bind(&raw mut pn),
                RvalueRef::bind(&mut __tmp_38),
            )
        }
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*((std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::top(
            LvalueRef::bind(&raw const pn),
        ))
        .as_ptr() as *const N))
            .n)
            .as_ptr(),
    );
    let mut cmp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool> =
        FnPtr::<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>::new(
            |a: ParameterObject<(i32, i32)>, b: ParameterObject<(i32, i32)>| -> bool {
                unsafe {
                    let a = a.as_ptr() as *mut (i32, i32);
                    let b = b.as_ptr() as *mut (i32, i32);
                    return ((*a).1) > ((*b).1);
                }
            },
        );
    object!(pc, std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::constructor_2(LvalueRef::bind(& cmp )));
    {
        temporary!(__tmp_39: (i32, i32) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_39 = (1, 9));
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::push_18 ( LvalueRef::bind(&raw mut pc ) , RvalueRef ::bind ( & mut __tmp_39 ) , )
        }
    };
    {
        temporary!(__tmp_40: (i32, i32) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_40 = (2, 3));
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::push_18 ( LvalueRef::bind(&raw mut pc ) , RvalueRef ::bind ( & mut __tmp_40 ) , )
        }
    };
    {
        temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_42: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_41 = 3);
            temporary!(__tmp_42 = 5);
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::emplace_19_int_int ( LvalueRef::bind(&raw mut pc ) , RvalueRef ::bind ( & mut __tmp_41 ) , RvalueRef ::bind ( & mut __tmp_42 ) , )
        }
    };
    'loop_: while ! ( std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::empty ( LvalueRef::bind(&raw const pc ) , ) ) { object!(__decomp_42,  (i32, i32)  , |__decomp_42| Constructor::construct( __decomp_42 , (( (std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::top ( LvalueRef::bind(&raw const pc ) , ) ).as_ptr() as *const (i32, i32)   ).bind_lvalue_const(),)) ); ;
let a : *mut i32 = &mut *(__decomp_42 ).get_mut::<0>() ;
;
let b : *mut i32 = &mut *(__decomp_42 ).get_mut::<1>() ;
;
;
std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::pop ( LvalueRef::bind(&raw mut pc ) , ) ;
libc:: printf ( c"%d-%d " .as_ptr() as *const libc::c_char ,     * a     ,     * b     , ) ;
}
    object!(
        sl,
        std_stack_int__std_list_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43 = 4);
            std_stack_int__std_list_int__std_allocator_int___::push_14(
                LvalueRef::bind(&raw mut sl),
                RvalueRef::bind(&mut __tmp_43),
            )
        }
    };
    object!(
        sv,
        std_stack_int__std_vector_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_44 = 6);
            std_stack_int__std_vector_int__std_allocator_int___::push_14(
                LvalueRef::bind(&raw mut sv),
                RvalueRef::bind(&mut __tmp_44),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((std_stack_int__std_list_int__std_allocator_int___::top_11(LvalueRef::bind(&raw mut sl)))
            .as_ptr() as *mut i32),
        *((std_stack_int__std_vector_int__std_allocator_int___::top_11(LvalueRef::bind(
            &raw mut sv,
        )))
        .as_ptr() as *mut i32),
    );
    return 0;
}
pub unsafe fn heap_rise_43(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<i32>,
    mut comp: std_less_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *mut i32;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(std_less_int_::operator_call(
            LvalueRef::bind(&raw const comp),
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
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = parent;
    }
    (*Subscripting::subscripting(
        (first).bind_lvalue_const(),
        (&(hole as isize)).bind_lvalue_const(),
    )
    .as_ptr()) = *value;
}
pub unsafe fn heap_rise_44(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<i32>,
    mut comp: std_greater_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *mut i32;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(std_greater_int_::operator_call(
            LvalueRef::bind(&raw const comp),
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
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = parent;
    }
    (*Subscripting::subscripting(
        (first).bind_lvalue_const(),
        (&(hole as isize)).bind_lvalue_const(),
    )
    .as_ptr()) = *value;
}
pub unsafe fn heap_rise_45(
    first: ParameterObject<RandomAccessIterator<N>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<N>,
    mut comp: std_less_N_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<N>;
    let value = value.as_ptr() as *mut N;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(std_less_N_::operator_call(
            LvalueRef::bind(&raw const comp),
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
            let _arg0: *mut N = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_arg0)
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
pub unsafe fn heap_rise_46(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<(i32, i32)>,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let value = value.as_ptr() as *mut (i32, i32);
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if {
            temporary!(__tmp_45: (i32, i32) = ZeroInitialization::zero_init());
            temporary!(__tmp_46: (i32, i32) = ZeroInitialization::zero_init());
            !({
                temporary!(
                    __tmp_45,
                    Constructor::construct(
                        &raw mut __tmp_45,
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(parent as isize)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_46,
                    Constructor::construct(&raw mut __tmp_46, ((value).bind_lvalue_const(),))
                );
                comp.call(
                    ParameterObject::bind(&mut __tmp_45),
                    ParameterObject::bind(&mut __tmp_46),
                )
            })
        } {
            break;
        }
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, i32),)
        {
            (__tmp_47,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_47).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = parent;
    }
    MoveAssignable::move_assign(
        (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr())
        .bind_lvalue(),
        (value).bind_rvalue(),
    )
    .as_ptr();
}
pub unsafe fn heap_adjust_47(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<i32>,
    mut comp: std_less_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *mut i32;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _a: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_less_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            child.prefix_dec();
        }
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_48,
                Constructor::construct(&raw mut __tmp_48, ((first).bind_lvalue_const(),))
            );
            heap_rise_43(
                ParameterObject::bind(&mut __tmp_48),
                hole,
                top,
                LvalueRef::bind(value),
                comp,
            )
        }
    };
}
pub unsafe fn heap_adjust_48(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<i32>,
    mut comp: std_greater_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *mut i32;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _a: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            child.prefix_dec();
        }
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_49,
                Constructor::construct(&raw mut __tmp_49, ((first).bind_lvalue_const(),))
            );
            heap_rise_44(
                ParameterObject::bind(&mut __tmp_49),
                hole,
                top,
                LvalueRef::bind(value),
                comp,
            )
        }
    };
}
pub unsafe fn heap_adjust_49(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<(i32, i32)>,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let value = value.as_ptr() as *mut (i32, i32);
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            temporary!(__tmp_50: (i32, i32) = ZeroInitialization::zero_init());
            temporary!(__tmp_51: (i32, i32) = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_50,
                    Constructor::construct(
                        &raw mut __tmp_50,
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(child as isize)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_51,
                    Constructor::construct(
                        &raw mut __tmp_51,
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(((child) - (1_i64)) as isize)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                comp.call(
                    ParameterObject::bind(&mut __tmp_50),
                    ParameterObject::bind(&mut __tmp_51),
                )
            }
        } {
            child.prefix_dec();
        }
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, i32),)
        {
            (__tmp_52,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_52).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, i32),)
        {
            (__tmp_53,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_53).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_54: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_54,
                Constructor::construct(&raw mut __tmp_54, ((first).bind_lvalue_const(),))
            );
            heap_rise_46(
                ParameterObject::bind(&mut __tmp_54),
                hole,
                top,
                LvalueRef::bind(value),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn push_heap_34(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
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
        let mut value: i32 = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_55,
                    Constructor::construct(&raw mut __tmp_55, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_43(
                    ParameterObject::bind(&mut __tmp_55),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn push_heap_36(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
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
        let mut value: i32 = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_56,
                    Constructor::construct(&raw mut __tmp_56, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_44(
                    ParameterObject::bind(&mut __tmp_56),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn push_heap_38(
    first: ParameterObject<RandomAccessIterator<N>>,
    last: ParameterObject<RandomAccessIterator<N>>,
    mut comp: std_less_N_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<N>;
    let last = last.as_ptr() as *mut RandomAccessIterator<N>;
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
            N::constructor_3(RvalueRef::bind(
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr())
            ))
        );
        {
            temporary!(__tmp_57: RandomAccessIterator<N> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_57,
                    Constructor::construct(&raw mut __tmp_57, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_45(
                    ParameterObject::bind(&mut __tmp_57),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn push_heap_39(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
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
        object!(value, (i32, i32), |value| Constructor::construct(
            value,
            ((Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const()
            )
            .as_ptr())
            .bind_rvalue(),)
        ));
        {
            temporary!(__tmp_58: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_58,
                    Constructor::construct(&raw mut __tmp_58, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_46(
                    ParameterObject::bind(&mut __tmp_58),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp.copy_from(),
                )
            }
        };
    }
}
pub unsafe fn pop_heap_35(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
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
        let mut value: i32 = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(0_isize)).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_59,
                    Constructor::construct(&raw mut __tmp_59, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_47(
                    ParameterObject::bind(&mut __tmp_59),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn pop_heap_37(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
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
        let mut value: i32 = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(0_isize)).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_60,
                    Constructor::construct(&raw mut __tmp_60, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_48(
                    ParameterObject::bind(&mut __tmp_60),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn pop_heap_40(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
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
        object!(value, (i32, i32), |value| Constructor::construct(
            value,
            ((Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const()
            )
            .as_ptr())
            .bind_rvalue(),)
        ));
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(0_isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, i32),)
        {
            (__tmp_61,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_61).bind_rvalue(),
            )
            .as_ptr(),
        };
        {
            temporary!(__tmp_62: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_62,
                    Constructor::construct(&raw mut __tmp_62, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_49(
                    ParameterObject::bind(&mut __tmp_62),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                    comp.copy_from(),
                )
            }
        };
    }
}
pub unsafe fn allocator_allocate_50(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_51(
    self_: LvalueRef<CxxAllocator<N>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut N {
    let self_ = self_.as_ptr() as *mut CxxAllocator<N>;
    return <CxxAllocator<N> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_52(
    self_: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, i32) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    return <CxxAllocator<(i32, i32)> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_53(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_54(_a0: LvalueRef<Const<CxxAllocator<N>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<N>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<N>() as u64) as usize;
}
pub unsafe fn allocator_max_size_55(_a0: LvalueRef<Const<CxxAllocator<(i32, i32)>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, i32)>() as u64) as usize;
}
pub unsafe fn allocator_construct_56(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_57(
    _a0: LvalueRef<CxxAllocator<N>>,
    mut object: *mut N,
    args: RvalueRef<N>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<N>;
    let args = args.as_ptr() as *mut N;
    {
        let __p: *mut N = (object as *mut ::libc::c_void).cast();
        N::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_58(
    _a0: LvalueRef<CxxAllocator<N>>,
    mut object: *mut N,
    args: LvalueRef<Const<N>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<N>;
    let args = args.as_ptr() as *const N;
    {
        let __p: *mut N = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_59(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: RvalueRef<(i32, i32)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_60(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: LvalueRef<Const<(i32, i32)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_61(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_62(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_63(_a0: LvalueRef<CxxAllocator<N>>, mut object: *mut N) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<N>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_64(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
}
pub unsafe fn allocator_operator_EqualEqual_65(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_66(
    _a0: LvalueRef<Const<CxxAllocator<N>>>,
    _a1: LvalueRef<Const<CxxAllocator<N>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<N>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<N>;
    return true;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, i32)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(i32, i32)>;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((*args_2, *args_3));
            __p
        });
    }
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
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for N {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        N::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for N {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
