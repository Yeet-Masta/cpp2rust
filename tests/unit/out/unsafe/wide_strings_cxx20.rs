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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char8_t_ptr_ {
    base_: *const u8,
}
impl std_reverse_iterator_const_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = *const u8;
    type Reference = LvalueRef<Const<u8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char8_t_ptr_ {
    base_: *mut u8,
}
impl std_reverse_iterator_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = *mut u8;
    type Reference = LvalueRef<u8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char_ptr_ {
    base_: *mut libc::c_char,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{
    __empty: EmptyObject,
}
impl std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ {
    pub unsafe fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> usize {
        let this =  this.as_ptr() as *const std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___  ;
        let chars =  chars.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        let self_ : *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = chars ;
        return {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            StringHash::hash( &(*temporary!(__tmp_0 = std::slice::from_raw_parts(   std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as *const libc::c_char    ,    (   std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<u16>() as u64   ) as usize    ).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() ) )  )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ {
    __empty: EmptyObject,
}
impl std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_view_char16_t__std_char_traits_char16_t__>>,
    ) -> usize {
        let this = this.as_ptr()
            as *const std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return {
            temporary!(__tmp_1: std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ = ZeroInitialization::zero_init());
            temporary!(__tmp_3: CxxAllocator<u16> = ZeroInitialization::zero_init());
            temporary!(__tmp_2: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
            {
                let __object = & ( * (temporary!(__tmp_1 = <std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() ) ) ) ;
                temporary!(__tmp_2, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_9(&raw mut __tmp_2, std_basic_string_view_char16_t__std_char_traits_char16_t__::data ( LvalueRef::bind(&raw const ( * chars ) ) , ) , std_basic_string_view_char16_t__std_char_traits_char16_t__::size ( LvalueRef::bind(&raw const ( * chars ) ) , ) , LvalueRef::bind(temporary!(__tmp_3 = CxxAllocator::zero_init() ) )) );
                std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_2 ) , )
            }
        };
    }
}
pub static mut npos_1: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const i32) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_wchar_t__std_char_traits_wchar_t__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
        return {
            let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const i32 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const i32 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_2(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*other.data_.offset((i) as isize));
                        let _b: *const i32 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_2(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn starts_with_35(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> bool {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (((*this).size_) >= (other.size_))
            && (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::__has_at(
                LvalueRef::bind(this),
                0_usize,
                other,
            ));
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_4 = 0_i32);
                char_traits_eq_3(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_4),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> bool {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (other.size_) {
                'for_body: {
                    if !({
                        let _a: *const i32 =
                            &(*(*this).data_.offset(((pos).wrapping_add(i)) as isize));
                        let _b: *const i32 = &(*other.data_.offset((i) as isize));
                        char_traits_eq_3(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    ) -> i32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const u16 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const u16 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const u16 = &(*other.data_.offset((i) as isize));
                        let _b: *const u16 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_5: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_5 = 0_u16);
                char_traits_eq_6(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_5),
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
#[is_three_way_comparable]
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
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    ) -> i32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const u32 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const u32 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const u32 = &(*other.data_.offset((i) as isize));
                        let _b: *const u32 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    data_: *const u8,
    size_: usize,
}
impl std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u8, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char8_t__std_char_traits_char8_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const u8 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const u8 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_10(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const u8 = &(*other.data_.offset((i) as isize));
                        let _b: *const u8 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_10(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__ci_ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__ci_ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__ci_,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__ci_;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: libc::c_char = *(*this).data_.offset((i) as isize);
                        let _b: libc::c_char = *other.data_.offset((i) as isize);
                        ci::lt(_a, _b)
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: libc::c_char = *other.data_.offset((i) as isize);
                        let _b: libc::c_char = *(*this).data_.offset((i) as isize);
                        ci::lt(_a, _b)
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
}
pub unsafe fn operator_eq_12(
    mut a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> bool {
    return ((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(
        LvalueRef::bind(&raw const b),
    ))) && ((std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_13(
    mut a: std_basic_string_view_char__ci_,
    mut b: std_basic_string_view_char__ci_,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 =
        std_basic_string_view_char__ci_::compare_29(LvalueRef::bind(&raw const a), b);
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_14(
    mut a: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    mut b: std_basic_string_view_char16_t__std_char_traits_char16_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char16_t__std_char_traits_char16_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_15(
    mut a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_16(
    mut a: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    mut b: std_basic_string_view_char8_t__std_char_traits_char8_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char8_t__std_char_traits_char8_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_17(
    mut a: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    mut b: std_basic_string_view_char32_t__std_char_traits_char32_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char32_t__std_char_traits_char32_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_literal_sv_18(
    mut chars: *const i32,
    mut n: usize,
) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    return {
        let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
            &raw mut __v,
            chars,
            n,
        );
        __v
    };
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
    pub unsafe fn constructor_14_2(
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
pub static mut npos_19: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_add_20(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    a: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut b: *const i32,
) {
    let a = a.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
        __return,
        RvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57(
                LvalueRef::bind(&raw mut (*a)),
                b,
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        ),
    );
    return;
}
pub unsafe fn operator_cmp_21(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return {
        let _a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_15(_a, _b)
    };
}
pub type anon_22 = usize;
pub const anon_22___local: anon_22 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub unsafe fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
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
        return if ((*this).capacity_) > (anon_22___local as usize) {
            (*this).capacity_
        } else {
            anon_22___local as usize
        };
    }
    pub unsafe fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > ((*this).size_) {
            {
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this ) , _n , c , )
            };
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this),
                n,
            );
        }
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
            LvalueRef::bind(this),
            n,
            0_i32,
        );
    }
    pub unsafe fn operator_index_48(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind ( & mut ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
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
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = chars ; let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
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
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let _n: usize  = ( * this ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (n) != (0_usize) {
            {
                let _to: *mut i32 = (*this).data_.offset((pos) as isize);
                let _from: *const i32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    _to, _from, _n,
                )
            };
            {
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (chars_n) == (0_usize) {
            return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size) > ((*this).capacity_) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114(
                LvalueRef::bind(this),
            ))
            .cast_const(),
            pos,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        {
            let _to: *mut i32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                _to, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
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
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn starts_with_156(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> bool {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            temporary!(__tmp_6: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = ZeroInitialization::zero_init());
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::starts_with_35 ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * this ) ) , ) ) ) ) ) , chars , )
        };
    }
    pub unsafe fn starts_with_158(this: LvalueRef<Const<Self>>, mut chars: *const i32) -> bool {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::starts_with_156 ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = ZeroInitialization::zero_init(); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(&raw mut __v, chars ) ;
__v } , ) ;
    }
    pub unsafe fn ends_with_160(this: LvalueRef<Const<Self>>, mut c: i32) -> bool {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (((*this).size_) != (0_usize))
            && (char_traits_eq_3(
                LvalueRef::bind(
                    &(*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_sub(1_usize)) as isize)),
                ),
                LvalueRef::bind(&c),
            ));
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_7 = 0_i32);
                char_traits_eq_3(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_7),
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
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if (n) < (((*this).size_).wrapping_sub(pos)) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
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
        ))) && ((n) > (anon_22___local as usize))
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
    pub unsafe fn operator_assign_22_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_80_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        mut f: FnPtr<fn(*mut i32, i32) -> i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
            LvalueRef::bind(this),
            n,
        );
        {
            let __object = this;
            let _n: usize = f.call(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this),
                ),
                n as i32,
            ) as usize;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(__object),
                _n,
            )
        };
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
    pub unsafe fn operator_add_assign_69_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn assign_80_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = *chars;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn erase_95_wchar_t_ptr_wchar_t_ptr_0_0(
        this: LvalueRef<Self>,
        mut first: *mut i32,
        mut last: *mut i32,
    ) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut pos : usize =   ( ( ( first as usize ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<i32>() .cast_signed() ) as i64 ) as usize   ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase(
            LvalueRef::bind(this),
            pos,
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64) as usize,
        );
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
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
pub static mut npos_23: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_24(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
    let b = b.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
    return {
        let _a: std_basic_string_view_char16_t__std_char_traits_char16_t__  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char16_t__std_char_traits_char16_t__  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_14(_a, _b)
    };
}
pub type anon_25 = usize;
pub const anon_25___local: anon_25 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    data_: *mut u16,
    size_: usize,
    capacity_: usize,
    empty_: u16,
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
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
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const u16,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        {
            let __object = this;
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , )
        };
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
        return if ((*this).capacity_) > (anon_25___local as usize) {
            (*this).capacity_
        } else {
            anon_25___local as usize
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
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u16
        };
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_8: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_8 = 0_u16);
                char_traits_eq_6(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_8),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_25___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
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
pub static mut npos_26: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_27(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
    let b = b.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
    return {
        let _a: std_basic_string_view_char32_t__std_char_traits_char32_t__  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char32_t__std_char_traits_char32_t__  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_17(_a, _b)
    };
}
pub type anon_28 = usize;
pub const anon_28___local: anon_28 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    data_: *mut u32,
    size_: usize,
    capacity_: usize,
    empty_: u32,
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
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
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const u32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        {
            let __object = this;
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , )
        };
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
        return if ((*this).capacity_) > (anon_28___local as usize) {
            (*this).capacity_
        } else {
            anon_28___local as usize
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
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const u32  = chars ; let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
    pub unsafe fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        return LvalueRef ::bind (  (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_57 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u32
        };
    }
    pub unsafe fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        'loop_: while ((pos) <= ((*this).size_)) && ((n) <= (((*this).size_).wrapping_sub(pos))) {
            'for_body: {
                if std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    pub unsafe fn find_124(this: LvalueRef<Const<Self>>, mut c: u32, mut pos: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_116 ( LvalueRef::bind(this ) , (   &raw mut c as *mut u32   ) .cast_const() , pos , 1_usize , ) ;
    }
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_9: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_9 = 0_u32);
                char_traits_eq_29(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_9),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_28___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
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
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: *const u32,
        mut n: usize,
    ) -> bool {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    if !({
                        let _a: *const u32 =
                            &(*(*this).data_.offset(((pos).wrapping_add(i)) as isize));
                        let _b: *const u32 = &(*chars.offset((i) as isize));
                        char_traits_eq_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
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
pub static mut npos_30: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_31(
    a: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
    let b = b.as_ptr()
        as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
    return {
        let _a: std_basic_string_view_char8_t__std_char_traits_char8_t__  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char8_t__std_char_traits_char8_t__  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_16(_a, _b)
    };
}
pub type anon_32 = usize;
pub const anon_32___local: anon_32 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    data_: *mut u8,
    size_: usize,
    capacity_: usize,
    empty_: u8,
    allocator_: CxxAllocator<u8>,
}
impl std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u8>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u8>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u8);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u8,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u8>;
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const u8,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u8>;
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const u8 = chars;
            let _n: usize  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__length ( chars , ) ;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn to_std_basic_string_view_char8_t__std_char_traits_char8_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char8_t__std_char_traits_char8_t__ {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return {
            let mut __v: std_basic_string_view_char8_t__std_char_traits_char8_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char8_t__std_char_traits_char8_t__::constructor_3(&raw mut __v, std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return if ((*this).capacity_) > (anon_32___local as usize) {
            (*this).capacity_
        } else {
            anon_32___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u8,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u8 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u8
        };
    }
    unsafe fn __length(mut chars: *const u8) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_10: u8 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_10 = 0_u8);
                char_traits_eq_33(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_10),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut u8, mut from: *const u8, mut n: usize) {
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
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u8;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u8 {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u8, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        if   ( n ) > ( std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_32___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u8 {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        let mut capacity : usize = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut u8 =
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const u8 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u8 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
}
impl Destructible for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            let _allocated: *mut u8 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut npos_34: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_add_35(
    __return: *mut std_basic_string_char__ci__std_allocator_char__,
    a: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
) {
    let a = a.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
    let b = b.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
    {
        let _a: *const libc::c_char = std_basic_string_char__ci__std_allocator_char__::data_113(
            LvalueRef::bind(&raw const (*a)),
        );
        let _a_n: usize = (*a).size_;
        let _b: *const libc::c_char = std_basic_string_char__ci__std_allocator_char__::data_113(
            LvalueRef::bind(&raw const (*b)),
        );
        let _b_n: usize = (*b).size_;
        std_basic_string_char__ci__std_allocator_char__::__concat(__return, _a, _a_n, _b, _b_n)
    };
    return;
}
pub unsafe fn operator_eq_36(
    a: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
    let b = b.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
    return (((*a).size_) == ((*b).size_))
        && ((std_basic_string_char__ci__std_allocator_char__::compare_147(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        )) == (0));
}
pub unsafe fn operator_cmp_37(
    a: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
    let b = b.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
    return {
        let _a: std_basic_string_view_char__ci_ =
            std_basic_string_char__ci__std_allocator_char__::to_std_basic_string_view_char__ci_(
                LvalueRef::bind(&raw const (*a)),
            );
        let _b: std_basic_string_view_char__ci_ =
            std_basic_string_char__ci__std_allocator_char__::to_std_basic_string_view_char__ci_(
                LvalueRef::bind(&raw const (*b)),
            );
        operator_cmp_13(_a, _b)
    };
}
pub type anon_38 = usize;
pub const anon_38___local: anon_38 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char__ci__std_allocator_char__ {
    data_: *mut libc::c_char,
    size_: usize,
    capacity_: usize,
    empty_: libc::c_char,
    allocator_: CxxAllocator<libc::c_char>,
}
impl std_basic_string_char__ci__std_allocator_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_basic_string_char__ci__std_allocator_char__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_char__ci__std_allocator_char__::__release(LvalueRef::bind(
            &raw mut (*other),
        ));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
        std_basic_string_char__ci__std_allocator_char__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const libc::c_char = chars;
            let _n: usize = std_basic_string_char__ci__std_allocator_char__::__length(chars);
            std_basic_string_char__ci__std_allocator_char__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn to_std_basic_string_view_char__ci_(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__ci_ {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return {
            let mut __v: std_basic_string_view_char__ci_ = ZeroInitialization::zero_init();
            std_basic_string_view_char__ci_::constructor_3(
                &raw mut __v,
                std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(this)),
                (*this).size_,
            );
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return if ((*this).capacity_) > (anon_38___local as usize) {
            (*this).capacity_
        } else {
            anon_38___local as usize
        };
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        if (n) > ((*this).capacity_) {
            std_basic_string_char__ci__std_allocator_char__::__reallocate(LvalueRef::bind(this), n);
        }
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__ci__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut libc::c_char = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__ci__std_allocator_char__::__grow(LvalueRef::bind(this), _n)
            };
            std_basic_string_char__ci__std_allocator_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char__ci__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                old,
                old_capacity,
            );
        } else {
            std_basic_string_char__ci__std_allocator_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__ci__std_allocator_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(this));
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const libc::c_char
        };
    }
    pub unsafe fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        'loop_: while ((pos) <= ((*this).size_)) && ((n) <= (((*this).size_).wrapping_sub(pos))) {
            'for_body: {
                if std_basic_string_char__ci__std_allocator_char__::__has_at(
                    LvalueRef::bind(this),
                    pos,
                    chars,
                    n,
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    pub unsafe fn find_123(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return {
            let __object = this;
            let _chars: *const libc::c_char = chars;
            let _n: usize = std_basic_string_char__ci__std_allocator_char__::__length(chars);
            std_basic_string_char__ci__std_allocator_char__::find_116(
                LvalueRef::bind(__object),
                _chars,
                pos,
                _n,
            )
        };
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        let other = other.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        return {
            let _a: *const libc::c_char =
                std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(this));
            let _a_n: usize = (*this).size_;
            let _b: *const libc::c_char = std_basic_string_char__ci__std_allocator_char__::data_113(
                LvalueRef::bind(&raw const (*other)),
            );
            let _b_n: usize = (*other).size_;
            std_basic_string_char__ci__std_allocator_char__::__compare(_a, _a_n, _b, _b_n)
        };
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while !(ci::eq(*chars.offset((n) as isize), 0 as libc::c_char)) {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut n: usize) {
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
    unsafe fn __compare(
        mut a: *const libc::c_char,
        mut a_n: usize,
        mut b: *const libc::c_char,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if {
                        let _a: libc::c_char = *a.offset((i) as isize);
                        let _b: libc::c_char = *b.offset((i) as isize);
                        ci::lt(_a, _b)
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: libc::c_char = *b.offset((i) as isize);
                        let _b: libc::c_char = *a.offset((i) as isize);
                        ci::lt(_a, _b)
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n) < (b_n) {
            -1_i32
        } else {
            if (a_n) > (b_n) { 1 } else { 0 }
        };
    }
    unsafe fn __concat(
        __return: *mut std_basic_string_char__ci__std_allocator_char__,
        mut a: *const libc::c_char,
        mut a_n: usize,
        mut b: *const libc::c_char,
        mut b_n: usize,
    ) {
        let string: *mut std_basic_string_char__ci__std_allocator_char__ =
            __return as *mut std_basic_string_char__ci__std_allocator_char__;
        std_basic_string_char__ci__std_allocator_char__::constructor_1(__return);
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_basic_string_char__ci__std_allocator_char__::reserve_44(
            LvalueRef::bind(&raw mut (*string)),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_char__ci__std_allocator_char__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            a,
            a_n,
        );
        std_basic_string_char__ci__std_allocator_char__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            b,
            b_n,
        );
        _returned_string.release();
        return;
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0 as libc::c_char;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut libc::c_char, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        if (n) > (std_basic_string_char__ci__std_allocator_char__::max_size(LvalueRef::bind(this)))
        {
            std::process::abort();
        }
        return if ((n)
            < ((2_usize).wrapping_mul(std_basic_string_char__ci__std_allocator_char__::capacity(
                LvalueRef::bind(this),
            ))))
            && ((n) > (anon_38___local as usize))
        {
            (2_usize).wrapping_mul(std_basic_string_char__ci__std_allocator_char__::capacity(
                LvalueRef::bind(this),
            ))
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        let mut capacity: usize = std_basic_string_char__ci__std_allocator_char__::__next_capacity(
            LvalueRef::bind((this).cast_const()),
            n,
        );
        let mut grown: *mut libc::c_char =
            std_basic_string_char__ci__std_allocator_char__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__ci__std_allocator_char__::__copy(grown, _from, _n)
        };
        (*this).capacity_ = capacity;
        let mut old: *mut libc::c_char = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        let mut moved: *mut libc::c_char =
            std_basic_string_char__ci__std_allocator_char__::__allocate(LvalueRef::bind(this), n);
        {
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__ci__std_allocator_char__::__copy(moved, _from, _n)
        };
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__ci__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> bool {
        let this = this.as_ptr() as *const std_basic_string_char__ci__std_allocator_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    if !({
                        let _a: libc::c_char =
                            *(*this).data_.offset(((pos).wrapping_add(i)) as isize);
                        let _b: libc::c_char = *chars.offset((i) as isize);
                        ci::eq(_a, _b)
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
}
impl Destructible for std_basic_string_char__ci__std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_string_char__ci__std_allocator_char__;
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__ci__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ci {
    __empty: EmptyObject,
}
impl ci {
    pub unsafe fn eq(mut a: libc::c_char, mut b: libc::c_char) -> bool {
        return (libcc2rs::ctype::tolower(a as i32)) == (libcc2rs::ctype::tolower(b as i32));
    }
    pub unsafe fn lt(mut a: libc::c_char, mut b: libc::c_char) -> bool {
        return (libcc2rs::ctype::tolower(a as i32)) < (libcc2rs::ctype::tolower(b as i32));
    }
    pub unsafe fn compare(
        mut a: *const libc::c_char,
        mut b: *const libc::c_char,
        mut n: usize,
    ) -> i32 {
        'loop_: while n.postfix_dec() != 0 {
            'for_body: {
                if ci::lt(*a, *b) {
                    return -1_i32;
                }
                if ci::lt(*b, *a) {
                    return 1;
                }
            }
            {
                a.prefix_inc();
                b.prefix_inc()
            };
        }
        return 0;
    }
    pub unsafe fn find(
        mut s: *const libc::c_char,
        mut n: usize,
        c: LvalueRef<Const<libc::c_char>>,
    ) -> *const libc::c_char {
        let c = c.as_ptr() as *const libc::c_char;
        'loop_: while n.postfix_dec() != 0 {
            'for_body: {
                if ci::eq(*s, *c) {
                    return s;
                }
            }
            s.prefix_inc();
        }
        return std::ptr::null();
    }
}
pub unsafe fn cx_39() -> usize {
    object!(
        s,
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        |s| {
            temporary!(__tmp_11: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(s, [97 as u32 , 98 as u32 , 99 as u32 , 0 as u32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_11 = CxxAllocator::zero_init() ) ))
        }
    );
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_add_assign_66 ( LvalueRef::bind(&raw mut s ) , [100 as u32 , 101 as u32 , 102 as u32 , 0 as u32 , ] .as_ptr() , ) ;
    return ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_124 ( LvalueRef::bind(&raw const s ) ,   101 as u32   , 0_usize , ) ) . wrapping_add ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size ( LvalueRef::bind(&raw const s ) , ) ) ;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    const _: () = assert!(true, "cx() == 10");;
    object!(a, std_basic_string_char__ci__std_allocator_char__, |a| {
        temporary!(__tmp_12: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        std_basic_string_char__ci__std_allocator_char__::constructor_10(
            a,
            c"Hello".as_ptr(),
            LvalueRef::bind(temporary!(__tmp_12 = CxxAllocator::zero_init())),
        )
    });
    object!(b, std_basic_string_char__ci__std_allocator_char__, |b| {
        temporary!(__tmp_13: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        std_basic_string_char__ci__std_allocator_char__::constructor_10(
            b,
            c"hELLO".as_ptr(),
            LvalueRef::bind(temporary!(__tmp_13 = CxxAllocator::zero_init())),
        )
    });
    {
        temporary!(__tmp_14: std_basic_string_char__ci__std_allocator_char__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %zu %s\n".as_ptr() as *const libc::c_char,
            ({
                let _a: *const std_basic_string_char__ci__std_allocator_char__ = &a;
                operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(&b))
            }) as i32,
            libcc2rs::is_lt({
                let _a: *const std_basic_string_char__ci__std_allocator_char__ = &a;
                operator_cmp_37(LvalueRef::bind(_a), LvalueRef::bind(&b))
            }) as i32,
            std_basic_string_char__ci__std_allocator_char__::find_123(
                LvalueRef::bind(&raw const a),
                c"LL".as_ptr(),
                0_usize,
            ),
            std_basic_string_char__ci__std_allocator_char__::c_str(LvalueRef::bind(
                &(*(temporary!(__tmp_14, {
                    let _a: *const std_basic_string_char__ci__std_allocator_char__ = &a;
                    operator_add_35(&raw mut __tmp_14, LvalueRef::bind(_a), LvalueRef::bind(&b))
                }))),
            )),
        )
    };
    object!(
        u,
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__,
        |u| {
            temporary!(__tmp_15: CxxAllocator<u8> = ZeroInitialization::zero_init());
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_10(u, [104 as u8 , 195 as u8 , 169 as u8 , 0 as u8 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_15 = CxxAllocator::zero_init() ) ))
        }
    );
    libc::printf(
        c"%zu %s\n".as_ptr() as *const libc::c_char,
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::size(
            LvalueRef::bind(&raw const u),
        ),
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::c_str(
            LvalueRef::bind(&raw const u),
        ) as *const libc::c_char,
    );
    object!(
        v,
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(
            [118 as i32, 105 as i32, 101 as i32, 119 as i32, 0 as i32,].as_ptr()
        )
    );
    object!(
        w,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w| {
            temporary!(__tmp_16: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_2(w, LvalueRef::bind(& v ), LvalueRef::bind(temporary!(__tmp_16 = CxxAllocator::zero_init() ) ))
        }
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_69_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(&raw mut w ) , LvalueRef ::bind ( & v ) , ) ;
    {
        temporary!(__tmp_17: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_17 = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::substr(
                    LvalueRef::bind(&raw const v),
                    1_usize,
                    18446744073709551615 as usize,
                )
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_assign_22_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(&raw mut w ) , LvalueRef ::bind ( & mut __tmp_17 ) , )
        }
    };
    libc::printf(
        c"%zu %d %d %d\n".as_ptr() as *const libc::c_char,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const w),
        ),
        ({
            let _a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const w ) , ) ;
            operator_eq_12(
                _a,
                operator_literal_sv_18(
                    [105 as i32, 101 as i32, 119 as i32, 0 as i32].as_ptr(),
                    3_usize,
                ),
            )
        }) as i32,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::starts_with_158(
            LvalueRef::bind(&raw const w),
            [105 as i32, 101 as i32, 0 as i32].as_ptr(),
        ) as i32,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::ends_with_160(
            LvalueRef::bind(&raw const w),
            120 as i32,
        ) as i32,
    );
    object!(
        x,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |x| {
            temporary!(__tmp_18: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_18,
                    literal_s_40(&raw mut __tmp_18, [113 as i32, 0 as i32,].as_ptr(), 1_usize,)
                );
                operator_add_20(
                    x,
                    RvalueRef::bind(&mut __tmp_18),
                    [114 as i32, 0 as i32].as_ptr(),
                )
            }
        }
    );
    let mut back : std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const x ) , ) ;
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
            &raw const back,
        )),
        libc::wcslen(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
                LvalueRef::bind(&raw const x),
            ),
        ),
    );
    {
        temporary!(__tmp_20: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_19, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_19, [52 as i32 , 50 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_20 = CxxAllocator::zero_init() ) )) );
                stoi_41(LvalueRef::bind(&mut __tmp_19), std::ptr::null_mut(), 10)
            },
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(
                    &(*(temporary!(__tmp_21, to_wstring_42(&raw mut __tmp_21, -17_i32,)))),
                ),
            ) as i32,
        )
    };
    {
        temporary!(__tmp_23: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        libc::printf(c"%g\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_22, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_22, [50 as i32 , 46 as i32 , 53 as i32 , 120 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_23 = CxxAllocator::zero_init() ) )) );
            stod_43(LvalueRef::bind(&mut __tmp_22), std::ptr::null_mut())
        })
    };
    {
        temporary!(__tmp_24: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind(&mut ( * (temporary!(__tmp_24, to_wstring_44 ( &raw mut __tmp_24 , 3.5_f64 , ) ) ) ) ) , 2_usize , ) ).as_ptr() as *mut i32 )     , )
    };
    let mut r: libcc2rs::StrongOrdering = {
        temporary!(__tmp_25: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_25,
                literal_s_45(
                    &raw mut __tmp_25,
                    [97 as u16, 98 as u16, 0 as u16,].as_ptr(),
                    2_usize,
                )
            );
            temporary!(
                __tmp_26,
                literal_s_45(
                    &raw mut __tmp_26,
                    [97 as u16, 99 as u16, 0 as u16,].as_ptr(),
                    2_usize,
                )
            );
            operator_cmp_24(
                LvalueRef::bind(&mut __tmp_25),
                LvalueRef::bind(&mut __tmp_26),
            )
        }
    };
    {
        temporary!(__tmp_27: std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ = ZeroInitialization::zero_init());
        temporary!(__tmp_29: CxxAllocator<u16> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_basic_string_view_char16_t__std_char_traits_char16_t__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::is_lt(r)) as i32,
            (({
                let __object = & ( * (temporary!(__tmp_27 = <std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() ) ) ) ;
                temporary!(__tmp_28, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(&raw mut __tmp_28, [97 as u16 , 98 as u16 , 0 as u16 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_29 = CxxAllocator::zero_init() ) )) );
                std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_28 ) , )
            }) == ({
                let __object = & ( * (temporary!(__tmp_30 = <std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ >::default() ) ) ) ;
                temporary!(
                    __tmp_31,
                    std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                        &raw mut __tmp_31,
                        [97 as u16, 98 as u16, 0 as u16,].as_ptr()
                    )
                );
                std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___::operator_call(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_31),
                )
            })) as i32,
        )
    };
    {
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_32 = 113 as i32);
            basic_string_std_erase_46(LvalueRef::bind(&mut x), LvalueRef::bind(&mut __tmp_32))
        }) as usize
    };
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const x),
        ),
    );
    0
}
pub unsafe fn basic_string_std_erase_46(
    self_: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    value: LvalueRef<Const<i32>>,
) -> usize {
    let self_ = self_.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let value = value.as_ptr() as *const i32;
    let mut kept: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const (*self_)),
            ))
        {
            'for_body: {
                if ! (     (   * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind(&raw mut ( * self_ ) ) , i , ) ).as_ptr() as *mut i32 )   ) == (   * value   )     ) { ( * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind(&raw mut ( * self_ ) ) , kept , ) ).as_ptr() as *mut i32 ) ) =   * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind(&raw mut ( * self_ ) ) , i , ) ).as_ptr() as *mut i32 )   ;
kept .prefix_inc() ;
}
            }
            i.prefix_inc();
        }
    }
    let mut erased: usize =
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const (*self_)),
        ) as u64)
            .wrapping_sub(kept as u64) as usize;
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
        LvalueRef::bind(&raw mut (*self_)),
        kept,
    );
    return erased;
}
pub unsafe fn stod_47(string: LvalueRef<Const<Vec<libc::c_char>>>, mut end: *mut usize) -> f64 {
    let string = string.as_ptr() as *const Vec<libc::c_char>;
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: f64 = libc::strtod(begin, &mut after as *mut *mut libc::c_char);
    if ((after).cast_const()) == (begin) {
        std::process::abort();
    }
    if (*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE) {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = (((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize;
    }
    return value;
}
pub unsafe fn stoi_48(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i32 {
    let string = string.as_ptr() as *const Vec<libc::c_char>;
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol(begin, &mut after as *mut *mut libc::c_char, base);
    if ((after).cast_const()) == (begin) {
        std::process::abort();
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        || ((value) != ((value as i32) as i64))
    {
        std::process::abort();
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = (((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize;
    }
    return value as i32;
}
pub unsafe fn narrow_number_49(
    __return: *mut Vec<libc::c_char>,
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let string = string.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    {
        let mut __begin2: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25(
                LvalueRef::bind(&raw const (*string)),
            );
        let mut __end2: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27(
                LvalueRef::bind(&raw const (*string)),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut c: i32 = *__begin2;
            {
                (chars).pop();
                (chars).push(if ((c) > (0)) && ((c) < (128)) {
                    c as libc::c_char
                } else {
                    '?' as libc::c_char
                });
                (chars).push(0)
            };
        }
    }
    __return.write(std::mem::replace(&mut chars, vec![0]));
    return;
}
pub unsafe fn widen_number_50(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    string: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let string = string.as_ptr() as *const Vec<libc::c_char>;
    let chars: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
        __return
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        __return,
    );
    let _returned_chars = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    {
        let mut __begin2: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*string).as_ptr().cast_mut());
        let mut __end2: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*string).as_ptr().add((*string).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin2).bind_lvalue(),
            (&mut __end2).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*chars)),
                c as i32,
            );
        }
    }
    _returned_chars.release();
    return;
}
pub unsafe fn stod_43(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: *mut usize,
) -> f64 {
    let string = string.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return {
        temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_33,
                narrow_number_49(&raw mut __tmp_33, LvalueRef::bind(string),)
            );
            stod_47(LvalueRef::bind(&mut __tmp_33), end)
        }
    };
}
pub unsafe fn stoi_41(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: *mut usize,
    mut base: i32,
) -> i32 {
    let string = string.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return {
        temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_34,
                narrow_number_49(&raw mut __tmp_34, LvalueRef::bind(string),)
            );
            stoi_48(LvalueRef::bind(&mut __tmp_34), end, base)
        }
    };
}
pub unsafe fn to_wstring_42(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut value: i32,
) {
    {
        temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_35 = i32::format_into(value, &mut std::fmt::NumBuffer::new())
                    .bytes()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            );
            widen_number_50(__return, LvalueRef::bind(&mut __tmp_35))
        }
    };
    return;
}
pub unsafe fn to_wstring_44(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut value: f64,
) {
    {
        temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_36 = libcc2rs::format_c(b"%f", &[VaArg::Double((value) as f64)])
                    .into_iter()
                    .map(|__b| __b as libc::c_char)
                    .chain([0])
                    .collect::<Vec<_>>()
            );
            widen_number_50(__return, LvalueRef::bind(&mut __tmp_36))
        }
    };
    return;
}
pub unsafe fn literal_s_40(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut chars: *const i32,
    mut n: usize,
) {
    {
        temporary!(__tmp_37: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(
            __return,
            chars,
            n,
            LvalueRef::bind(temporary!(__tmp_37 = CxxAllocator::zero_init())),
        )
    };
    return;
}
pub unsafe fn literal_s_45(
    __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    mut chars: *const u16,
    mut n: usize,
) {
    {
        temporary!(__tmp_38: CxxAllocator<u16> = ZeroInitialization::zero_init());
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_9(__return, chars , n , LvalueRef::bind(temporary!(__tmp_38 = CxxAllocator::zero_init() ) ))
    };
    return;
}
pub unsafe fn char_traits_eq_3(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_6(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_29(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_33(a: LvalueRef<Const<u8>>, b: LvalueRef<Const<u8>>) -> bool {
    let a = a.as_ptr() as *const u8;
    let b = b.as_ptr() as *const u8;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_2(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_5(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    {
        return ((*a) as i32) < ((*b) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_8(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_10(a: LvalueRef<Const<u8>>, b: LvalueRef<Const<u8>>) -> bool {
    let a = a.as_ptr() as *const u8;
    let b = b.as_ptr() as *const u8;
    {
        return ((*a) as i32) < ((*b) as i32);
    }
    panic!("ub: non-void function does not return a value")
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
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_char__ci__std_allocator_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__ci__std_allocator_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__ci__std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__ci__std_allocator_char__::move_assign is never defined"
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
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const npos_1);
    std::cell::LazyCell::force(&*&raw const npos_19);
    std::cell::LazyCell::force(&*&raw const npos_23);
    std::cell::LazyCell::force(&*&raw const npos_26);
    std::cell::LazyCell::force(&*&raw const npos_30);
    std::cell::LazyCell::force(&*&raw const npos_34);
}
