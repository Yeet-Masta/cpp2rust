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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_int_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_int_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_int_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut i32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_reverse_iterator_int_ptr_;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_reverse_iterator_int_ptr_;
        let mut position: *mut i32 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&mut (*position));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_int_ptr_> {
        let this = this.as_ptr() as *mut std_reverse_iterator_int_ptr_;
        (*this).base_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_std_byte_ptr_ {
    base_: *const u8,
}
impl std_reverse_iterator_const_std_byte_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_std_byte_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = *const u8;
    type Reference = LvalueRef<Const<u8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
) -> bool {
    let a = a.as_ptr() as *const std_reverse_iterator_int_ptr_;
    let b = b.as_ptr() as *const std_reverse_iterator_int_ptr_;
    return (std_reverse_iterator_int_ptr_::base(LvalueRef::bind(&raw const (*a))))
        == (std_reverse_iterator_int_ptr_::base(LvalueRef::bind(&raw const (*b))));
}
pub static mut disable_sized_range_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_borrowed_range_12: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_borrowed_range_13: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_borrowed_range_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_borrowed_range_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_borrowed_range_16: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut dynamic_extent_17: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_4_1(this: *mut Self, array: *const [i32; 4]) {
        (&raw mut (*this).data_).write((*array).as_ptr());
        (&raw mut (*this).size_).write(4_u64 as usize);
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_5_2(this: *mut Self, array: LvalueRef<[i32; 3]>) {
        let array = array.as_ptr() as *mut [i32; 3];
        (&raw mut (*this).data_).write(((*array).as_mut_ptr()).cast_const());
        (&raw mut (*this).size_).write(3_u64 as usize);
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_7_3(this: *mut Self, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).data_).write(((*range).data()).cast_const());
        (&raw mut (*this).size_).write((*range).size());
        std_span_const_int__18446744073709551615_::__check((*this).size_);
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_7_4(this: *mut Self, range: LvalueRef<Const<CxxVector<i32>>>) {
        let range = range.as_ptr() as *const CxxVector<i32>;
        (&raw mut (*this).data_).write((*range).data().cast_const());
        (&raw mut (*this).size_).write((*range).size());
        std_span_const_int__18446744073709551615_::__check((*this).size_);
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_9_5(
        this: *mut Self,
        other: LvalueRef<Const<std_span_int__18446744073709551615_>>,
    ) {
        let other = other.as_ptr() as *const std_span_int__18446744073709551615_;
        (&raw mut (*this).data_).write(
            (std_span_int__18446744073709551615_::data(LvalueRef::bind(&raw const (*other))))
                .cast_const(),
        );
        (&raw mut (*this).size_).write(std_span_int__18446744073709551615_::size(LvalueRef::bind(
            &raw const (*other),
        )));
        std_span_const_int__18446744073709551615_::__check((*this).size_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_const_int__18446744073709551615_ {
    data_: *const i32,
    size_: usize,
}
impl std_span_const_int__18446744073709551615_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_span_const_int__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl Default for std_span_const_int__18446744073709551615_ {
    fn default() -> Self {
        unsafe {
            std_span_const_int__18446744073709551615_ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *mut i32, mut count: usize) {
        (&raw mut (*this).data_).write(if (count) == (0_usize) {
            std::ptr::null_mut()
        } else {
            to_address_19(first)
        });
        (&raw mut (*this).size_).write(count);
        std_span_int__18446744073709551615_::__check(count);
    }
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<i32>>,
        last: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
        let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
        (&raw mut (*this).data_).write(
            if Cpp17EqualityComparable::is_equal(
                (first).bind_lvalue_const(),
                (last).bind_lvalue_const(),
            ) {
                std::ptr::null_mut()
            } else {
                to_address_20(LvalueRef::bind(first))
            },
        );
        (&raw mut (*this).size_).write(
            ({
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (last).bind_lvalue_const(),
                    (first).bind_lvalue_const(),
                );
                __r
            }) as usize,
        );
        std_span_int__18446744073709551615_::__check((*this).size_);
    }
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_5_3(this: *mut Self, array: LvalueRef<[i32; 3]>) {
        let array = array.as_ptr() as *mut [i32; 3];
        (&raw mut (*this).data_).write((*array).as_mut_ptr());
        (&raw mut (*this).size_).write(3_u64 as usize);
    }
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_7_4(this: *mut Self, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).data_).write((*range).data());
        (&raw mut (*this).size_).write((*range).size());
        std_span_int__18446744073709551615_::__check((*this).size_);
    }
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_9_5(this: *mut Self, other: LvalueRef<Const<std_span_int__4_>>) {
        let other = other.as_ptr() as *const std_span_int__4_;
        (&raw mut (*this).data_)
            .write(std_span_int__4_::data(LvalueRef::bind(&raw const (*other))));
        (&raw mut (*this).size_)
            .write(std_span_int__4_::size(LvalueRef::bind(&raw const (*other))));
        std_span_int__18446744073709551615_::__check((*this).size_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_int__18446744073709551615_ {
    data_: *mut i32,
    size_: usize,
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn size_bytes(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return ((*this).size_ as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64) as usize;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn front(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return LvalueRef::bind(
            &mut (*((std_span_int__18446744073709551615_::operator_index(
                LvalueRef::bind(&raw const (*this)),
                0_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn back(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_span_int__18446744073709551615_::operator_index(
                    LvalueRef::bind(&raw const (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        if (i) >= ((*this).size_) {
            std::process::abort();
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn rbegin(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_int_ptr_ {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return {
            let mut __v: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_int_ptr_::constructor_2(
                &raw mut __v,
                std_span_int__18446744073709551615_::end(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn rend(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_int_ptr_ {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return {
            let mut __v: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_int_ptr_::constructor_2(
                &raw mut __v,
                std_span_int__18446744073709551615_::begin(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn last(
        this: LvalueRef<Const<Self>>,
        mut count: usize,
    ) -> std_span_int__18446744073709551615_ {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        return {
            let mut __v: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init();
            std_span_int__18446744073709551615_::constructor_2_1(
                &raw mut __v,
                (*this).data_.offset(
                    (((*this).size_).wrapping_sub(std_span_int__18446744073709551615_::__at_most(
                        LvalueRef::bind(this),
                        count,
                    ))) as isize,
                ),
                count,
            );
            __v
        };
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
    unsafe fn __at_most(this: LvalueRef<Const<Self>>, mut count: usize) -> usize {
        let this = this.as_ptr() as *const std_span_int__18446744073709551615_;
        if (count) > ((*this).size_) {
            std::process::abort();
        }
        return count;
    }
}
impl std_span_int__4_ {
    pub unsafe fn constructor_4_1(this: *mut Self, array: *mut [i32; 4]) {
        (&raw mut (*this).data_).write((*array).as_mut_ptr());
        (&raw mut (*this).size_).write(4_u64 as usize);
    }
}
pub static mut extent_22: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 4_u64 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_int__4_ {
    data_: *mut i32,
    size_: usize,
}
impl std_span_int__4_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_int__4_;
        return (*this).size_;
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__4_;
        if (i) >= ((*this).size_) {
            std::process::abort();
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__4_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__4_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__4_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn subspan(
        this: LvalueRef<Const<Self>>,
        mut offset: usize,
        mut count: usize,
    ) -> std_span_int__18446744073709551615_ {
        let this = this.as_ptr() as *const std_span_int__4_;
        let mut rest: usize = ((*this).size_)
            .wrapping_sub(std_span_int__4_::__at_most(LvalueRef::bind(this), offset));
        if ((count) != (18446744073709551615 as usize)) && ((count) > (rest)) {
            std::process::abort();
        }
        return {
            let mut __v: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init();
            std_span_int__18446744073709551615_::constructor_2_1(
                &raw mut __v,
                (*this).data_.offset((offset) as isize),
                if (count) == (18446744073709551615 as usize) {
                    rest
                } else {
                    count
                },
            );
            __v
        };
    }
    unsafe fn __at_most(this: LvalueRef<Const<Self>>, mut count: usize) -> usize {
        let this = this.as_ptr() as *const std_span_int__4_;
        if (count) > ((*this).size_) {
            std::process::abort();
        }
        return count;
    }
    pub unsafe fn first_22_2(this: LvalueRef<Const<Self>>) -> std_span_int__2_ {
        let this = this.as_ptr() as *const std_span_int__4_;
        return {
            let mut __v: std_span_int__2_ = ZeroInitialization::zero_init();
            std_span_int__2_::constructor_2_1(
                &raw mut __v,
                (*this).data_,
                std_span_int__4_::__at_most(LvalueRef::bind(this), 2_u64 as usize),
            );
            __v
        };
    }
}
impl std_span_int__2_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *mut i32, mut count: usize) {
        (&raw mut (*this).data_).write(if (count) == (0_usize) {
            std::ptr::null_mut()
        } else {
            to_address_19(first)
        });
        (&raw mut (*this).size_).write(count);
        std_span_int__2_::__check(count);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_int__2_ {
    data_: *mut i32,
    size_: usize,
}
impl std_span_int__2_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_int__2_;
        return (*this).size_;
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_span_int__2_;
        if (i) >= ((*this).size_) {
            std::process::abort();
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__2_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__2_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_span_int__2_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        if ((2_u64 as usize) != (18446744073709551615 as usize)) && ((count) != (2_u64 as usize)) {
            std::process::abort();
        }
    }
}
impl std_span_const_std_byte__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *const u8, mut count: usize) {
        (&raw mut (*this).data_).write(if (count) == (0_usize) {
            std::ptr::null()
        } else {
            to_address_24(first)
        });
        (&raw mut (*this).size_).write(count);
        std_span_const_std_byte__18446744073709551615_::__check(count);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_const_std_byte__18446744073709551615_ {
    data_: *const u8,
    size_: usize,
}
impl std_span_const_std_byte__18446744073709551615_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_const_std_byte__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr() as *const std_span_const_std_byte__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr() as *const std_span_const_std_byte__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr() as *const std_span_const_std_byte__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_char__18446744073709551615_ {
    pub unsafe fn constructor_7_1(this: *mut Self, range: LvalueRef<Vec<libc::c_char>>) {
        let range = range.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).data_).write(((*range).as_mut_ptr()).cast_const());
        (&raw mut (*this).size_).write((*range).len() - 1);
        std_span_const_char__18446744073709551615_::__check((*this).size_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_const_char__18446744073709551615_ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_span_const_char__18446744073709551615_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_const_char__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_span_const_char__18446744073709551615_;
        if (i) >= ((*this).size_) {
            std::process::abort();
        }
        return LvalueRef::bind(&(*(*this).data_.offset((i) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_span_const_char__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_span_const_char__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_span_const_char__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__4_ {}
impl std_span_int__2_ {}
impl std_span_const_std_byte__18446744073709551615_ {}
impl std_span_const_char__18446744073709551615_ {}
pub unsafe fn as_bytes_27(
    mut s: std_span_int__18446744073709551615_,
) -> std_span_const_std_byte__18446744073709551615_ {
    return {
        let mut __v: std_span_const_std_byte__18446744073709551615_ =
            ZeroInitialization::zero_init();
        std_span_const_std_byte__18446744073709551615_::constructor_2_1(
            &raw mut __v,
            std_span_int__18446744073709551615_::data(LvalueRef::bind(&raw const s)) as *const u8,
            std_span_int__18446744073709551615_::size_bytes(LvalueRef::bind(&raw const s)),
        );
        __v
    };
}
pub unsafe fn total_28(mut s: std_span_const_int__18446744073709551615_) -> i32 {
    let mut t: i32 = 0;
    {
        let mut __begin1: *const i32 =
            std_span_const_int__18446744073709551615_::begin(LvalueRef::bind(&raw const s));
        let mut __end1: *const i32 =
            std_span_const_int__18446744073709551615_::end(LvalueRef::bind(&raw const s));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *__begin1;
            t += x;
        }
    }
    return t;
}
pub unsafe fn fill_29(mut s: std_span_int__18446744073709551615_, mut v: i32) {
    {
        let mut __begin1: *mut i32 =
            std_span_int__18446744073709551615_::begin(LvalueRef::bind(&raw const s));
        let mut __end1: *mut i32 =
            std_span_int__18446744073709551615_::end(LvalueRef::bind(&raw const s));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut i32 = &mut (*__begin1);
            (*x) = v.postfix_inc();
        }
    }
}
pub unsafe fn fixed_30(mut s: std_span_int__4_) -> i32 {
    return (((4_u64 as u64).wrapping_mul(100_u64) as u64).wrapping_add(
        (*((std_span_int__4_::operator_index(
            LvalueRef::bind(&raw const s),
            (4_u64 as u64).wrapping_sub(1_u64) as usize,
        ))
        .as_ptr() as *mut i32)) as u64,
    )) as i32;
}
pub unsafe fn fixed_31(mut s: std_span_int__2_) -> i32 {
    return (((2_u64 as u64).wrapping_mul(100_u64) as u64).wrapping_add(
        (*((std_span_int__2_::operator_index(
            LvalueRef::bind(&raw const s),
            (2_u64 as u64).wrapping_sub(1_u64) as usize,
        ))
        .as_ptr() as *mut i32)) as u64,
    )) as i32;
}
pub unsafe fn tab_32(o: LvalueRef<Stream>) -> LvalueRef<Stream> {
    let o = o.as_ptr() as *mut Stream;
    return LvalueRef::bind(
        &mut (*{
            (*o).put_c_str((c"\t".as_ptr()) as *const libc::c_char);
            &mut (*o)
        }),
    );
}
pub unsafe fn skip_33(i: LvalueRef<Stream>) -> LvalueRef<Stream> {
    let i = i.as_ptr() as *mut Stream;
    let mut c: libc::c_char = 0 as libc::c_char;
    {
        (*i).get_char(&mut c);
    };
    return LvalueRef::bind(i);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [i32; 4] = [1, 2, 3, 4];
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([5, 6, 7,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    object!(cv, CxxVector<i32>, |cv| Constructor::construct(
        cv,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 1,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    let mut r: [i32; 3] = [7, 8, 9];
    libc::printf(
        c"%d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        total_28({
            let mut __v: std_span_const_int__18446744073709551615_ =
                ZeroInitialization::zero_init();
            std_span_const_int__18446744073709551615_::constructor_4_1(&raw mut __v, &a);
            __v
        }),
        total_28({
            let mut __v: std_span_const_int__18446744073709551615_ =
                ZeroInitialization::zero_init();
            std_span_const_int__18446744073709551615_::constructor_7_3(
                &raw mut __v,
                LvalueRef::bind(&mut v),
            );
            __v
        }),
        total_28({
            let mut __v: std_span_const_int__18446744073709551615_ =
                ZeroInitialization::zero_init();
            std_span_const_int__18446744073709551615_::constructor_7_4(
                &raw mut __v,
                LvalueRef::bind(&cv),
            );
            __v
        }),
        total_28({
            let mut __v: std_span_const_int__18446744073709551615_ =
                ZeroInitialization::zero_init();
            std_span_const_int__18446744073709551615_::constructor_5_2(
                &raw mut __v,
                LvalueRef::bind(&mut r),
            );
            __v
        }),
        total_28(<std_span_const_int__18446744073709551615_>::default()),
    );
    fill_29(
        {
            let mut __v: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init();
            std_span_int__18446744073709551615_::constructor_7_4(
                &raw mut __v,
                LvalueRef::bind(&mut v),
            );
            __v
        },
        10,
    );
    {
        temporary!(__tmp_0: std_span_int__4_ = ZeroInitialization::zero_init());
        fill_29(
            std_span_int__4_::subspan(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_0,
                        std_span_int__4_::constructor_4_1(&raw mut __tmp_0, &mut a)
                    ))),
                ),
                1_usize,
                2_usize,
            ),
            50,
        )
    };
    {
        temporary!(__tmp_1: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init());
        fill_29(
            std_span_int__18446744073709551615_::last(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_1,
                        std_span_int__18446744073709551615_::constructor_5_3(
                            &raw mut __tmp_1,
                            LvalueRef::bind(&mut r)
                        )
                    ))),
                ),
                1_usize,
            ),
            77,
        )
    };
    libc::printf(
        c"%d %d %d %d %d %d\n".as_ptr() as *const libc::c_char,
        *(v).element(2_usize),
        a[(0) as usize],
        a[(1) as usize],
        a[(2) as usize],
        a[(3) as usize],
        r[2_usize],
    );
    object!(s, std_span_int__4_::constructor_4_1(&mut a));
    const _: () = assert!(true, "decltype(s)::extent == 4");;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        fixed_30(s),
        fixed_31(std_span_int__4_::first_22_2(LvalueRef::bind(&raw const s))),
    );
    object!(
        d,
        std_span_int__18446744073709551615_::constructor_9_5(LvalueRef::bind(&s))
    );
    libc::printf(
        c"%zu %zu %d %d %d\n".as_ptr() as *const libc::c_char,
        std_span_int__18446744073709551615_::size(LvalueRef::bind(&raw const d)),
        std_span_int__18446744073709551615_::size_bytes(LvalueRef::bind(&raw const d)),
        std_span_int__18446744073709551615_::empty(LvalueRef::bind(&raw const d)) as i32,
        *((std_span_int__18446744073709551615_::front(LvalueRef::bind(&raw const d))).as_ptr()
            as *mut i32),
        *((std_span_int__18446744073709551615_::back(LvalueRef::bind(&raw const d))).as_ptr()
            as *mut i32),
    );
    {
        let _first: *mut i32 =
            std_span_int__18446744073709551615_::begin(LvalueRef::bind(&raw const d));
        let _last: *mut i32 =
            std_span_int__18446744073709551615_::end(LvalueRef::bind(&raw const d));
        sort_34(
            _first,
            _last,
            FnPtr::<fn(i32, i32) -> bool>::new(|mut x: i32, mut y: i32| -> bool {
                unsafe {
                    return (x) > (y);
                }
            }),
        )
    };
    {
        let mut it: std_reverse_iterator_int_ptr_ =
            std_span_int__18446744073709551615_::rbegin(LvalueRef::bind(&raw const d));
        'loop_: while {
            temporary!(__tmp_2: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
            !({
                let _a: *const std_reverse_iterator_int_ptr_ = &it;
                temporary!(
                    __tmp_2 =
                        std_span_int__18446744073709551615_::rend(LvalueRef::bind(&raw const d),)
                );
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_2))
            })
        } {
            'for_body: {
                libc::printf(
                    c"%d ".as_ptr() as *const libc::c_char,
                    *((std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(
                        &raw const it,
                    )))
                    .as_ptr() as *mut i32),
                );
            }
            std_reverse_iterator_int_ptr_::operator_inc_8(LvalueRef::bind(&raw mut it));
        }
    }
    {
        temporary!(__tmp_3: std_span_const_std_byte__18446744073709551615_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu\n".as_ptr() as *const libc::c_char,
            std_span_const_std_byte__18446744073709551615_::size(LvalueRef::bind(
                &(*(temporary!(__tmp_3 = as_bytes_27(d,)))),
            )),
        )
    };
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abc".as_ptr(),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_str = DestroyGuard::new(&raw mut str);
    object!(
        cs,
        std_span_const_char__18446744073709551615_::constructor_7_1(LvalueRef::bind(&mut str))
    );
    libc::printf(
        c"%c%zu\n".as_ptr() as *const libc::c_char,
        (*((std_span_const_char__18446744073709551615_::operator_index(
            LvalueRef::bind(&raw const cs),
            1_usize,
        ))
        .as_ptr() as *const libc::c_char)) as i32,
        std_span_const_char__18446744073709551615_::size(LvalueRef::bind(&raw const cs)),
    );
    object!(e, std_span_int__18446744073709551615_, |e| {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        std_span_int__18446744073709551615_::constructor_3_2(
            e,
            ParameterObject::bind(temporary!(__tmp_4 = (v).begin())),
            ParameterObject::bind(temporary!(
                __tmp_5,
                Subtraction::subtraction(
                    &raw mut __tmp_5,
                    (&mut ((v).end())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            )),
        )
    });
    d = e;
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        total_28({
            let mut __v: std_span_const_int__18446744073709551615_ =
                ZeroInitialization::zero_init();
            std_span_const_int__18446744073709551615_::constructor_9_5(
                &raw mut __v,
                LvalueRef::bind(&d),
            );
            __v
        }),
    );
    match (match (((basic_ostream_operator_LessLess_35(
        LvalueRef::bind(
            &mut (*{
                (*libcc2rs::cout_unsafe()).put(1);
                &mut (*libcc2rs::cout_unsafe())
            }),
        ),
        Some(tab_32 as unsafe fn(LvalueRef<Stream>) -> LvalueRef<Stream>),
    ))
    .as_ptr() as *mut Stream) as *mut Stream,)
    {
        (__tmp_7,) => {
            (*__tmp_7).put(2);
            &raw mut (*__tmp_7)
        }
    } as *mut Stream,)
    {
        (__tmp_6,) => {
            (*__tmp_6).endl();
        }
    };
    0
}
pub unsafe fn sort_34(
    mut first: *mut i32,
    mut last: *mut i32,
    mut comp: FnPtr<fn(i32, i32) -> bool>,
) {
    {
        temporary!(__tmp_8: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_9: *mut i32 = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(__tmp_8 = first)).bind_parameter_object(),
            (temporary!(__tmp_9 = last)).bind_parameter_object(),
            (&mut (comp.copy_from())).bind_parameter_object(),
        )
    };
}
pub unsafe fn to_address_19(mut p: *mut i32) -> *mut i32 {
    return p;
}
pub unsafe fn to_address_24(mut p: *const u8) -> *const u8 {
    return p;
}
pub unsafe fn to_address_20(p: LvalueRef<Const<RandomAccessIterator<i32>>>) -> *mut i32 {
    let p = p.as_ptr() as *const RandomAccessIterator<i32>;
    {
        return to_address_19(Indirection::indirection((p).bind_lvalue_const()).as_ptr());
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn basic_ostream_operator_LessLess_35(
    self_: LvalueRef<Stream>,
    mut f: Option<unsafe fn(LvalueRef<Stream>) -> LvalueRef<Stream>>,
) -> LvalueRef<Stream> {
    let self_ = self_.as_ptr() as *mut Stream;
    return LvalueRef::bind(((f).unwrap()(LvalueRef::bind(self_))).as_ptr() as *mut Stream);
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_2);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_3);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_4);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_5);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_6);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_7);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_8);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_9);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_10);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_11);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_12);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_13);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_14);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_15);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_16);
    std::cell::LazyCell::force(&*&raw const dynamic_extent_17);
    std::cell::LazyCell::force(&*&raw const extent_22);
}
