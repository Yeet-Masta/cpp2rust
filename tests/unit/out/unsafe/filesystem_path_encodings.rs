#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut __is_ratio_v_0: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
    __empty: EmptyObject,
}
pub static mut in_place_index_3: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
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
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    base_: *const u16,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *const u16;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    base_: *const u32,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *const u32;
    type Reference = LvalueRef<Const<u32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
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
pub struct std_reverse_iterator_char16_t_ptr_ {
    base_: *mut u16,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *mut u16;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    base_: *mut u32,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *mut u32;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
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
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    data_: *const u16,
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u16, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u16) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char16_t__std_char_traits_char16_t__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<u16>> {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0_u16);
                char_traits_eq_7(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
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
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    data_: *const u32,
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u32) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char32_t__std_char_traits_char32_t__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_1 = 0_u32);
                char_traits_eq_9(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut first: *const u32,
        mut last: *const u32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_14_3(
        this: *mut Self,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ;
    }
}
pub static mut npos_10: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_11 = usize;
pub const anon_11___local: anon_11 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if ((*this).capacity_) > (anon_11___local as usize) {
            (*this).capacity_
        } else {
            anon_11___local as usize
        };
    }
    pub unsafe fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind ( & ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const i32
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_2 = 0_i32);
                char_traits_eq_12(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_2),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut i32
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_11___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const u32,
        mut last: *const u32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = *chars;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut npos_13: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_14 = usize;
pub const anon_14___local: anon_14 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    data_: *mut u16,
    size_: usize,
    capacity_: usize,
    empty_: u16,
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u16,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return {
            let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if ((*this).capacity_) > (anon_14___local as usize) {
            (*this).capacity_
        } else {
            anon_14___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u16 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u16
        };
    }
    unsafe fn __copy(mut to: *mut u16, mut from: *const u16, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u16;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u16, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        if   ( n ) > ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_14___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut capacity : usize = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u16 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut moved : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_15: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_16 = usize;
pub const anon_16___local: anon_16 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    data_: *mut u32,
    size_: usize,
    capacity_: usize,
    empty_: u32,
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return {
            let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if ((*this).capacity_) > (anon_16___local as usize) {
            (*this).capacity_
        } else {
            anon_16___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let other =  other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u32
        };
    }
    unsafe fn __copy(mut to: *mut u32, mut from: *const u32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u32;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        if   ( n ) > ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_16___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut capacity : usize = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut moved : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as u32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind (  (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut preferred_separator_18: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { '/' as libc::c_char });
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub unsafe fn operator_div_19(
    __return: *mut std_filesystem_path,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    __return.write((*a).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind(&raw mut (*result)),
        LvalueRef::bind(b),
    );
    _returned_result.release();
    return;
}
pub unsafe fn operator_eq_20(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_56(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        == (0);
}
pub unsafe fn operator_ne_21(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_56(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        != (0);
}
pub unsafe fn operator_lt_22(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_56(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        < (0);
}
pub unsafe fn operator_le_23(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_56(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        <= (0);
}
pub unsafe fn operator_gt_24(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_56(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        > (0);
}
pub unsafe fn operator_ge_25(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_56(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        >= (0);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_filesystem_path {
    pathname_: Vec<libc::c_char>,
}
impl std_filesystem_path {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pathname_).write(vec![0]);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*other).pathname_, vec![0]));
        {
            ((*other).pathname_).clear();
            ((*other).pathname_).push(0)
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        s: RvalueRef<Vec<libc::c_char>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*s), vec![0]));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write((*s).clone());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_3: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_3 = CxxAllocator::zero_init());
                basic_string_construct_26(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&s),
                    LvalueRef::bind(&mut __tmp_3),
                )
            }
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut s: *const libc::c_char,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(
            std::slice::from_raw_parts(s, (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        mut s: *const i32,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_5: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_4, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_4, s , LvalueRef::bind(temporary!(__tmp_5 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_4),
                )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_filesystem_path::__cpp2rust_encode(&raw mut (*this).pathname_, LvalueRef::bind(s));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_7: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_6, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(&raw mut __tmp_6, LvalueRef::bind(& s ), LvalueRef::bind(temporary!(__tmp_7 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_6),
                )
            }
        };
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut s: *const u16,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_13(
            this,
            {
                let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        std_filesystem_path::constructor_13(this, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        mut s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(vec![0]);
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while (i)
                < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                    LvalueRef::bind(&raw const s),
                ))
            {
                'for_body: {
                    let mut c : u32 =   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) , i , ) ).as_ptr() as *const u16 ) ) as u32   ;
                    if ((c) >= (55296_u32))
                        && ((c) < (56320_u32))
                        && (((i).wrapping_add(1_usize))
                            < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                LvalueRef::bind(&raw const s),
                            )))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     (   ( c ) . wrapping_sub ( 55296_u32 )   ) << ( 10 )     ) ) . wrapping_add (   (   (   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) ,   * i .prefix_inc()   , ) ).as_ptr() as *const u16 ) ) as i32   ) - ( 56320 )   ) as u32   ) ;
                    }
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut wide ) ,   c as i32   , ) ;
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).pathname_ = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_8,
                        std_filesystem_path::__cpp2rust_encode(
                            &raw mut __tmp_8,
                            LvalueRef::bind(&wide),
                        )
                    ))),
                    vec![0],
                );
            }
        };
    }
    pub unsafe fn constructor_14(
        this: *mut Self,
        mut s: *const u32,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_16(
            this,
            {
                let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub unsafe fn constructor_15(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        std_filesystem_path::constructor_16(this, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        mut s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_10: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_9, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(&raw mut __tmp_9, std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(&raw const s ) , ) , std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(&raw const s ) , ) , LvalueRef::bind(temporary!(__tmp_10 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_9),
                )
            }
        };
    }
    pub unsafe fn operator_assign_20(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        {
            (*this).pathname_ = std::mem::replace(&mut (*s), vec![0]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_21(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            (*this).pathname_ = (*s).clone();
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_22(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            __s.push(0);
            ((*this).pathname_) = __s;
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_20(
                LvalueRef::bind(&raw mut (*this)),
                RvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_21(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_25(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_22(LvalueRef::bind(&raw mut (*this)), s))
                .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*p))))
            || (std_filesystem_path::empty(LvalueRef::bind((this).cast_const())))
        {
            return LvalueRef::bind(
                &mut (*((assign!((*this) = *p)).as_ptr() as *mut std_filesystem_path)),
            );
        }
        if std_filesystem_path::has_filename(LvalueRef::bind((this).cast_const())) {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('/' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_add_assign_30(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_31(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            ((*this).pathname_).append_chars((*s).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_32(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        basic_string_operator_PlusEqual_27(
            LvalueRef::bind(&mut (*this).pathname_),
            LvalueRef::bind(&s),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_33(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            ((*this).pathname_).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_11 = { c };
            ((*this).pathname_).pop();
            ((*this).pathname_).push(__tmp_11);
            ((*this).pathname_).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_add_assign_30(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            ((*this).pathname_).clear();
            ((*this).pathname_).push(0)
        };
    }
    pub unsafe fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_12 =
                { std_filesystem_path::filename_position(LvalueRef::bind((this).cast_const())) };
            ((*this).pathname_).replace_chars(__tmp_12, usize::MAX, &[]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::remove_filename(LvalueRef::bind(this));
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(replacement),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        let position: usize =
            std_filesystem_path::extension_position(LvalueRef::bind((this).cast_const()));
        if (position) != (usize::MAX) {
            {
                ((*this).pathname_).replace_chars(position, usize::MAX, &[]);
            };
        }
        if (!(std_filesystem_path::empty(LvalueRef::bind(&raw const (*replacement)))))
            && (((&(*replacement)).pathname_[0_usize] as i32) != (('.' as libc::c_char) as i32))
        {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('.' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*replacement).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _other: *mut Vec<libc::c_char> = &mut (*other).pathname_;
            basic_string_swap_28(LvalueRef::bind(_self_), LvalueRef::bind(_other))
        };
    }
    pub unsafe fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(&(*this).pathname_);
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).as_ptr();
    }
    pub unsafe fn to_Veclibcc_char(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::__cpp2rust_decode(__return, LvalueRef::bind(&(*this).pathname_));
        return;
    }
    pub unsafe fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::wstring(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let result: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = __return as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_13: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            let __range2 : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = temporary!(__tmp_13, std_filesystem_path::wstring ( LvalueRef::bind(this ) , &raw mut __tmp_13 , ) ) ;
            let mut __begin2 : *mut i32 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut ( * __range2 ) ) , ) ;
            let mut __end2: *mut i32 =
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(&raw mut (*__range2)),
                );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: i32 = *__begin2;
                let mut code: u32 = c as u32;
                if (code) >= (65536_u32) {
                    code = (code).wrapping_sub(65536_u32);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   ( ( 55296_u32 ) . wrapping_add (     ( code ) >> ( 10 )     ) ) as u16   , ) ;
                    code = (56320_u32).wrapping_add((code) & (1023_u32));
                }
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   code as u16   , ) ;
            }
        }
        _returned_result.release();
        return;
    }
    pub unsafe fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::u16string(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| std_filesystem_path::wstring(LvalueRef::bind(this), wide,)
        );
        {
            temporary!(__tmp_14: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const wide ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const wide ) , ) , LvalueRef::bind(temporary!(__tmp_14 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::u32string(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn compare_57(
        this: LvalueRef<Const<Self>>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return {
            temporary!(__tmp_15: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_15,
                    std_filesystem_path::constructor_5(
                        &raw mut __tmp_15,
                        LvalueRef::bind(s),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_56(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_15),
                )
            }
        };
    }
    pub unsafe fn compare_58(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_16: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_16,
                    std_filesystem_path::constructor_6(
                        &raw mut __tmp_16,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_56(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_16),
                )
            }
        };
    }
    pub unsafe fn compare_59(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_17: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_17,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_17,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_56(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_17),
                )
            }
        };
    }
    pub unsafe fn root_name(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        return;
    }
    pub unsafe fn root_directory(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_7(
                __return,
                c"/".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return);
        };
        return;
    }
    pub unsafe fn root_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::root_directory(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn relative_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_18 = {
                        let mut __tmp_19 =
                            { std_filesystem_path::relative_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_19)
                            ..::std::cmp::min(
                                (__tmp_19).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn parent_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if !(std_filesystem_path::has_relative_path(LvalueRef::bind(this))) {
            __return.write((*this).clone());
            return;
        }
        let mut end: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        'loop_: while ((end) > (0_usize))
            && (((&(*this)).pathname_[(end).wrapping_sub(1_usize)] as i32)
                == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if ((end) == (0_usize))
                && (std_filesystem_path::has_root_directory(LvalueRef::bind(this)))
            {
                std_filesystem_path::constructor_7(
                    __return,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_20 = {
                            let __range = (0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn filename(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_21 = {
                        let mut __tmp_22 =
                            { std_filesystem_path::filename_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_22)
                            ..::std::cmp::min(
                                (__tmp_22).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn stem(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let end: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_23 = if (end) == (usize::MAX) {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn extension(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if (start) == (usize::MAX) {
                std_filesystem_path::constructor_1(__return);
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_24 = {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).len() <= 1;
    }
    pub unsafe fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return false;
    }
    pub unsafe fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (!(((*this).pathname_).len() <= 1))
            && (((&(*this)).pathname_[0_usize] as i32) == (('/' as libc::c_char) as i32));
    }
    pub unsafe fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::relative_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_25: std_filesystem_path = ZeroInitialization::zero_init());
            !(std_filesystem_path::empty(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_25,
                    std_filesystem_path::parent_path(LvalueRef::bind(this), &raw mut __tmp_25,)
                ))),
            )))
        };
    }
    pub unsafe fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::filename_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_filename(LvalueRef::bind(this));
    }
    pub unsafe fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::extension_position(LvalueRef::bind(this))) != (usize::MAX);
    }
    pub unsafe fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return !(std_filesystem_path::has_root_directory(LvalueRef::bind(this)));
    }
    pub unsafe fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        object!(result, std_filesystem_path, |result| {
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this),
                result,
                LvalueRef::bind(base),
            )
        });
        __return.write(
            (*if std_filesystem_path::empty(LvalueRef::bind(&raw const result)) {
                &(*this) as *const std_filesystem_path
            } else {
                &result as *const std_filesystem_path
            })
            .clone(),
        );
        return;
    }
    pub unsafe fn __cpp2rust_quoted(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec!['\"' as libc::c_char; (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).pathname_).len() - 1) {
                'for_body: {
                    if (((&(*this)).pathname_[i] as i32) == (('\"' as libc::c_char) as i32))
                        || (((&(*this)).pathname_[i] as i32) == (('\\' as libc::c_char) as i32))
                    {
                        {
                            (result).pop();
                            (result).push('\\' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        let mut __tmp_26 = { (&(*this)).pathname_[i] };
                        (result).pop();
                        (result).push(__tmp_26);
                        (result).push(0)
                    };
                }
                i.prefix_inc();
            }
        }
        {
            (result).pop();
            (result).push('\"' as libc::c_char);
            (result).push(0)
        };
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let separator: usize = ((*this).pathname_).rfind_chars(&['/' as libc::c_char], usize::MAX);
        return if (separator) == (usize::MAX) {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    unsafe fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let dot: usize = ((*this).pathname_).rfind_chars(&['.' as libc::c_char], usize::MAX);
        if ((dot) == (usize::MAX))
            || ((dot) <= (start))
            || (((dot) == ((start).wrapping_add(1_usize)))
                && (((&(*this)).pathname_[start] as i32) == (('.' as libc::c_char) as i32))
                && (((dot).wrapping_add(1_usize)) == (((*this).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    unsafe fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut position: usize = 0_usize;
        'loop_: while ((position) < (((*this).pathname_).len() - 1))
            && (((&(*this)).pathname_[position] as i32) == (('/' as libc::c_char) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    unsafe fn __cpp2rust_encode(
        __return: *mut Vec<libc::c_char>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while   ( i ) < ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * s ) ) , ) )   { 'for_body: { let c : u32 =   ( * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * s ) ) , i , ) ).as_ptr() as *const i32 ) ) as u32   ;
;
;
if   ( c ) < ( 128_u32 )   { {(result ).pop(); (result ).push(   c as libc::c_char    ); (result ).push(0)} ;
break 'for_body ;
} if   ( c ) < ( 2048_u32 )   { {(result ).pop(); (result ).push(   (   ( 192_u32 ) | (     ( c ) >> ( 6 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { if   ( c ) < ( 65536_u32 )   { {(result ).pop(); (result ).push(   (   ( 224_u32 ) | (     ( c ) >> ( 12 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { {(result ).pop(); (result ).push(   (   ( 240_u32 ) | (     ( c ) >> ( 18 )     )   ) as libc::c_char    ); (result ).push(0)} ;
{(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 12 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 6 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     ( c ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} i .prefix_inc() ;
}
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn __cpp2rust_decode(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        let result: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = __return as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*s).len() - 1) {
            let first: u32 = ((&(*s))[i] as u8) as u32;
            let length: usize = if (first) < (128_u32) {
                1
            } else {
                if (first) < (224_u32) {
                    2
                } else {
                    if (first) < (240_u32) { 3 } else { 4 }
                }
            } as usize;
            let mut c: u32 = if (length) == (1_usize) {
                first
            } else {
                (first) & ((255_u32) >> ((length).wrapping_add(1_usize)))
            };
            {
                let mut j: usize = 1_usize;
                'loop_: while ((j) < (length)) && (((i).wrapping_add(j)) < ((*s).len() - 1)) {
                    'for_body: {
                        c = ((c) << (6))
                            | ((((&(*s))[(i).wrapping_add(j)] as u8) as u32) & (63_u32));
                    }
                    j.prefix_inc();
                }
            }
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*result)),
                c as i32,
            );
            i = (i).wrapping_add(length);
        }
        _returned_result.release();
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        if (this) != (other) {
            {
                (*this).pathname_ = std::mem::replace(&mut (*other).pathname_, vec![0]);
            };
            {
                ((*other).pathname_).clear();
                ((*other).pathname_).push(0)
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_29(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return (((*a).path_) == ((*b).path_)) && (((*a).position_) == ((*b).position_));
}
pub unsafe fn operator_ne_30(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return !({
        let _a: *const std_filesystem_path_iterator = a;
        operator_eq_29(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_path_iterator {
    path_: *const std_filesystem_path,
    position_: usize,
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).path_).write(std::ptr::null());
        (&raw mut (*this).position_).write(0_usize);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut p: *const std_filesystem_path,
        mut position: usize,
    ) {
        (&raw mut (*this).path_).write(p);
        (&raw mut (*this).position_).write(position);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return LvalueRef::bind(&(*this).element_);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const std_filesystem_path {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return &(*this).element_ as *const std_filesystem_path;
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let size: usize = (*s).len() - 1;
        if (((*this).position_) < (size))
            && (((&(*s))[(*this).position_] as i32) != (('/' as libc::c_char) as i32))
        {
            (*this).position_ = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if ((*this).position_) == (usize::MAX) {
                (*this).position_ = (size).wrapping_add(1_usize);
            } else {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this),
                    LvalueRef::bind(s),
                );
            }
        } else if ((*this).position_) < (size) {
            std_filesystem_path_iterator::skip_separators(
                LvalueRef::bind(this),
                LvalueRef::bind(s),
            );
            if ((*this).position_) == (size) {
                (*this).position_ = (size).wrapping_add(1_usize);
            }
        } else {
            (*this).position_ = (size).wrapping_add(1_usize);
        }
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    pub unsafe fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let mut end: usize = (*this).position_;
        if (end) > ((*s).len() - 1) {
            end = (*s).len() - 1;
            if (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
                && (std_filesystem_path::has_relative_path(LvalueRef::bind(
                    &raw const (*(*this).path_),
                )))
            {
                (*this).position_ = end;
                std_filesystem_path_iterator::load(LvalueRef::bind(this));
                return LvalueRef::bind(&mut (*this));
            }
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) != (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        (*this).position_ = end;
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    unsafe fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        'loop_: while (((*this).position_) < ((*s).len() - 1))
            && (((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32))
        {
            (*this).position_.prefix_inc();
        }
    }
    unsafe fn load(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        if ((*this).position_) >= ((*s).len() - 1) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).element_));
        } else if ((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32) {
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(&raw mut (*this).element_),
                c"/".as_ptr(),
            );
        } else {
            let mut end: usize = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if (end) == (usize::MAX) {
                end = (*s).len() - 1;
            }
            {
                temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_27 = {
                            let mut __tmp_28 = { (*this).position_ };
                            let __range = (__tmp_28)
                                ..::std::cmp::min(
                                    (__tmp_28)
                                        .saturating_add((end).wrapping_sub((*this).position_)),
                                    (*s).len() - 1,
                                );
                            let mut __tmp1 = (&(*s))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(&raw mut (*this).element_),
                        RvalueRef::bind(&mut __tmp_27),
                    )
                }
            };
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_path_iterator;
        (&raw mut (*this).path_).write((*_a0).path_);
        (&raw mut (*this).position_).write((*_a0).position_);
        std_filesystem_path::constructor_3(
            &raw mut (*this).element_,
            RvalueRef::bind(&mut (*_a0).element_),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            if std_filesystem_path::empty(LvalueRef::bind(this)) {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            (((*this).pathname_).len() - 1).wrapping_add(1_usize),
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn compare_56(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::has_root_directory(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::has_root_directory(LvalueRef::bind(&raw const (*p))) as i32)
        {
            return if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            let order: i32 = (*((std_filesystem_path::native(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const b),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>))
                        .chars(),
                ) as i32;
            if (order) != (0) {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        return if {
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        } {
            1
        } else {
            if {
                let _a: *const std_filesystem_path_iterator = &b;
                operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_normal(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::empty(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        let absolute: bool = std_filesystem_path::has_root_directory(LvalueRef::bind(this));
        object!(names, CxxVector<Vec<libc::c_char>>, |names| {
            Constructor::construct(names, ())
        });
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| {
                std_filesystem_path::begin(LvalueRef::bind(this), it)
            });
            'loop_: while {
                temporary!(__tmp_29: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                {
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_29,
                        std_filesystem_path::end(LvalueRef::bind(this), &raw mut __tmp_29,)
                    );
                    operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_29))
                }
            } {
                'for_body: {
                    let name: *const Vec<libc::c_char> =
                        (std_filesystem_path::native(LvalueRef::bind(
                            &raw const (*std_filesystem_path_iterator::operator_arrow(
                                LvalueRef::bind(&raw const it),
                            )),
                        )))
                        .as_ptr() as *const Vec<libc::c_char>;
                    if (*name) == {
                        std::slice::from_raw_parts(
                            c"/".as_ptr(),
                            (0..).take_while(|&i| *(c"/".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        break 'for_body;
                    }
                    if ((*name).len() <= 1)
                        || ((*name) == {
                            std::slice::from_raw_parts(
                                c".".as_ptr(),
                                (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        is_directory = true;
                    } else if (*name) != {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    } else if (!((names).empty()))
                        && ((*(names).back()) != {
                            std::slice::from_raw_parts(
                                c"..".as_ptr(),
                                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        CxxVector::pop_back((&mut names).bind_lvalue());
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
            }
        }
        let mut result: Vec<libc::c_char> = {
            let mut __tmp_30 = {
                if absolute {
                    c"/".as_ptr()
                } else {
                    c"".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_30,
                (0..).take_while(|&i| *(__tmp_30).add(i) != 0).count() + 1,
            )
            .to_vec()
        };
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((names).size()) {
                'for_body: {
                    if (i) > (0_usize) {
                        {
                            (result).pop();
                            (result).push('/' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        (result).append_chars((*(names).element(i)).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && ((*(names).back()) != {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        {
            {
                (result).pop();
                (result).push('/' as libc::c_char);
                (result).push(0)
            };
        }
        if (result).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return,
                LvalueRef::bind(&result),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*base))) as i32)
        {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*base)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*base)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) && ({
            let _a: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const a)))
                    .as_ptr() as *const std_filesystem_path));
            let _b: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const b)))
                    .as_ptr() as *const std_filesystem_path));
            operator_eq_20(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_eq_29(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_eq_29(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        } {
            'for_body: {
                if (*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    == {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                {
                    depth.prefix_dec();
                } else if (!(std_filesystem_path::empty(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))) && ((*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    != {
                        std::slice::from_raw_parts(
                            c".".as_ptr(),
                            (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    })
                {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ((depth) == (0))
            && (({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_eq_29(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            }) || (std_filesystem_path::empty(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            ))))
        {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        if (depth) >= (0) {
            'loop_: while (depth) > (0) {
                'for_body: {
                    {
                        temporary!(__tmp_31: std_filesystem_path = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_31,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_31,
                                    c"..".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind(&raw mut (*result)),
                                LvalueRef::bind(&mut __tmp_31),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                let _a: *const std_filesystem_path_iterator = &a;
                operator_ne_30(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind(&raw mut (*result)),
                        LvalueRef::bind(
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const a,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path)),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            }
        }
        _returned_result.release();
        return;
    }
}
pub unsafe fn u8path_31(__return: *mut std_filesystem_path, source: *const [libc::c_char; 4]) {
    std_filesystem_path::constructor_7(
        __return,
        (*source).as_ptr(),
        std_filesystem_path_format_auto_format,
    );
    return;
}
pub unsafe fn encodings_32() {
    object!(p, std_filesystem_path, |p| u8path_31(
        p,
        &std::mem::transmute(*b"a/b\0"),
    ));
    {
        temporary!(__tmp_32: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %zu\n".as_ptr() as *const libc::c_char,
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_32,
                        std_filesystem_path::u16string(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_32,
                        )
                    ))),
                ),
            ),
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_33,
                        std_filesystem_path::u32string(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_33,
                        )
                    ))),
                ),
            ),
        )
    };
    {
        temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_34,
                std_filesystem_path::generic_string(
                    LvalueRef::bind(&raw const p),
                    &raw mut __tmp_34,
                )
            ))
            .as_ptr(),
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    encodings_32();
    0
}
pub unsafe fn basic_string_swap_28(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *mut Vec<libc::c_char>;
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_construct_26(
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
pub unsafe fn basic_string_operator_PlusEqual_27(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_35 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_36 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_35, __tmp_36).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_7(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_9(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_12(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(args));
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_0);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_1);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_2);
    std::cell::LazyCell::force(&*&raw const in_place_index_3);
    std::cell::LazyCell::force(&*&raw const npos_10);
    std::cell::LazyCell::force(&*&raw const npos_13);
    std::cell::LazyCell::force(&*&raw const npos_15);
    std::cell::LazyCell::force(&*&raw const preferred_separator_18);
}
