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
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_identity {
    __empty: EmptyObject,
}
impl std_identity {
    pub unsafe fn operator_call_1_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<libc::c_char>,
    ) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *mut libc::c_char;
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_const_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<libc::c_char>>,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *const libc::c_char;
        return LvalueRef::bind(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_equal_to {
    __empty: EmptyObject,
}
impl std_ranges_equal_to {
    pub unsafe fn operator_call_1_const_char_ref_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<libc::c_char>>,
        u_: LvalueRef<libc::c_char>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_equal_to;
        let t_ = t_.as_ptr() as *const libc::c_char;
        let u_ = u_.as_ptr() as *mut libc::c_char;
        return ((*t_) as i32) == ((*u_) as i32);
    }
    pub unsafe fn operator_call_1_const_char_ref_const_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<libc::c_char>>,
        u_: LvalueRef<Const<libc::c_char>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_equal_to;
        let t_ = t_.as_ptr() as *const libc::c_char;
        let u_ = u_.as_ptr() as *const libc::c_char;
        return ((*t_) as i32) == ((*u_) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unreachable_sentinel_t {
    __empty: EmptyObject,
}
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
pub unsafe fn __memcmp_1(
    mut first1_: *const libc::c_char,
    mut first2_: *const libc::c_char,
    mut num_: usize,
) -> i32 {
    const _: () = assert!(
        (::std::mem::size_of::<libc::c_char>()) == (::std::mem::size_of::<libc::c_char>()),
        "sizeof(_Tp) == sizeof(_Up)"
    );;
    {
        return {
            let mut tmp_0_ = {
                (::std::mem::size_of::<libc::c_char>() as u64).wrapping_mul(num_ as u64) as usize
            };
            let sa = core::slice::from_raw_parts(
                (first1_ as *const ::libc::c_void) as *const u8,
                tmp_0_,
            );
            let sb = core::slice::from_raw_parts(
                (first2_ as *const ::libc::c_void) as *const u8,
                tmp_0_,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __memcmp_2(mut first1_: *const i32, mut first2_: *const i32, mut num_: usize) -> i32 {
    const _: () = assert!(
        (::std::mem::size_of::<i32>()) == (::std::mem::size_of::<i32>()),
        "sizeof(_Tp) == sizeof(_Up)"
    );;
    {
        return {
            let mut tmp_1_ =
                { (::std::mem::size_of::<i32>() as u64).wrapping_mul(num_ as u64) as usize };
            let sa = core::slice::from_raw_parts(
                (first1_ as *const ::libc::c_void) as *const u8,
                tmp_1_,
            );
            let sb = core::slice::from_raw_parts(
                (first2_ as *const ::libc::c_void) as *const u8,
                tmp_1_,
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut disable_sized_range_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_int__ref_arr3arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_const_char_ptr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            {
                return std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [i32; 3],
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return (*t_).as_mut_ptr().offset((0) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec((*t_).as_mut_ptr()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::begin_5(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_char_ptr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long_long__unsigned_long_long_>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_unsigned_long_long__unsigned_long_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long_long__unsigned_long_long_::begin(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_int__ref_arr3arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_const_char_ptr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            {
                return std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [i32; 3],
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return (*t_).as_mut_ptr().offset((3 as usize) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec(
                    (*t_).as_mut_ptr().add((*t_).len() - 1),
                ));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::end_7(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_char_ptr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long_long__unsigned_long_long_>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_unsigned_long_long__unsigned_long_long_;
        {
            {
                return std_ranges_iota_view_unsigned_long_long__unsigned_long_long_::end_9(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Size {
    __empty: EmptyObject,
}
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            {
                return std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Empty {
    __empty: EmptyObject,
}
impl std_ranges___access__Empty {
    unsafe fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___access__Empty;
        let t_ = t_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            return std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                &raw const (*t_),
            ));
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut begin_5: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_6: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_7: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_8: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_char__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ {
    __empty: EmptyObject,
}
pub static mut enable_view_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut enable_view_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_11: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___distance_fn {
    __empty: EmptyObject,
}
impl std_ranges___distance_fn {
    pub unsafe fn operator_call_2_const_char_ptr_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<*const libc::c_char>>,
        last_: LvalueRef<Const<*const libc::c_char>>,
    ) -> isize {
        let this = this.as_ptr() as *const std_ranges___distance_fn;
        let first_ = first_.as_ptr() as *const *const libc::c_char;
        let last_ = last_.as_ptr() as *const *const libc::c_char;
        return (((*last_) as usize)
            .wrapping_sub((*first_) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
    }
    pub unsafe fn operator_call_2_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<*mut i32>>,
        last_: LvalueRef<Const<*mut i32>>,
    ) -> isize {
        let this = this.as_ptr() as *const std_ranges___distance_fn;
        let first_ = first_.as_ptr() as *const *mut i32;
        let last_ = last_.as_ptr() as *const *mut i32;
        return (((*last_) as usize)
            .wrapping_sub((*first_) as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize;
    }
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
        last_: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    ) -> i64 {
        let this = this.as_ptr() as *const std_ranges___distance_fn;
        let first_ = first_.as_ptr() as *const RandomAccessIterator<libc::c_char>;
        let last_ = last_.as_ptr() as *const RandomAccessIterator<libc::c_char>;
        return ({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (last_).bind_lvalue_const(),
                (first_).bind_lvalue_const(),
            );
            __r
        }) as i64;
    }
    pub unsafe fn operator_call_3_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> isize {
        let this = this.as_ptr() as *const std_ranges___distance_fn;
        let r_ = r_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            return std_ranges___access__Size::operator_call_2_class_std_basic_string_view_char__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_7)),
                ),
                LvalueRef::bind(r_),
            ) as isize;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut distance_12: std::cell::LazyCell<std_ranges___distance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___distance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_13: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __invoke_14(
    f: LvalueRef<std_identity>,
    args: LvalueRef<Const<libc::c_char>>,
) -> LvalueRef<Const<libc::c_char>> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *const libc::c_char;
    {
        return LvalueRef::bind(
            &(*((std_identity::operator_call_1_const_char_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *const libc::c_char)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: LvalueRef<std_identity>,
    args: LvalueRef<libc::c_char>,
) -> LvalueRef<libc::c_char> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_char_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut libc::c_char)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_16(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<Const<libc::c_char>>,
    args_2: LvalueRef<libc::c_char>,
) -> bool {
    let f = f.as_ptr() as *mut std_ranges_equal_to;
    let args_1 = args_1.as_ptr() as *const libc::c_char;
    let args_2 = args_2.as_ptr() as *mut libc::c_char;
    {
        return std_ranges_equal_to::operator_call_1_const_char_ref_char_ref(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_17(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<Const<libc::c_char>>,
    args_2: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let f = f.as_ptr() as *mut std_ranges_equal_to;
    let args_1 = args_1.as_ptr() as *const libc::c_char;
    let args_2 = args_2.as_ptr() as *const libc::c_char;
    {
        return {
            let _t_: *const libc::c_char = args_1;
            let _u_: *const libc::c_char = args_2;
            std_ranges_equal_to::operator_call_1_const_char_ref_const_char_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_t_),
                LvalueRef::bind(_u_),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __is_normal_iterator_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_normal_iterator_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_normal_iterator_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___equal_fn {
    __empty: EmptyObject,
}
impl std_ranges___equal_fn {
    pub unsafe fn operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        mut first1_: *const libc::c_char,
        mut last1_: *const libc::c_char,
        mut first2_: *const libc::c_char,
        mut last2_: *const libc::c_char,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        {
            {
                {
                    let mut d1_: isize =
                        std_ranges___distance_fn::operator_call_2_const_char_ptr_const_char_ptr(
                            LvalueRef::bind(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut distance_12,
                                )),
                            ),
                            LvalueRef::bind(&first1_),
                            LvalueRef::bind(&last1_),
                        );
                    let mut d2_: isize =
                        std_ranges___distance_fn::operator_call_2_const_char_ptr_const_char_ptr(
                            LvalueRef::bind(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut distance_12,
                                )),
                            ),
                            LvalueRef::bind(&first2_),
                            LvalueRef::bind(&last2_),
                        );
                    if (d1_) != (d2_) {
                        return false;
                    };
                    let use_memcmp_: bool =
                        ((true) || (false)) && ((1_u32) != 0) && (true) && (true) && (true);
                    {
                        {
                            let len_: usize = (((last1_ as usize)
                                .wrapping_sub(first1_ as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                as i64) as usize;
                            if len_ != 0 {
                                return !(__memcmp_1(first1_, first2_, len_) != 0);
                            }
                        }
                        return true;
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_int_ptr_int_ptr_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        mut first1_: *mut i32,
        mut last1_: *mut i32,
        mut first2_: *mut i32,
        mut last2_: *mut i32,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        {
            {
                {
                    let mut d1_: isize = std_ranges___distance_fn::operator_call_2_int_ptr_int_ptr(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut distance_12,
                            )),
                        ),
                        LvalueRef::bind(&first1_),
                        LvalueRef::bind(&last1_),
                    );
                    let mut d2_: isize = std_ranges___distance_fn::operator_call_2_int_ptr_int_ptr(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut distance_12,
                            )),
                        ),
                        LvalueRef::bind(&first2_),
                        LvalueRef::bind(&last2_),
                    );
                    if (d1_) != (d2_) {
                        return false;
                    };
                    let use_memcmp_: bool =
                        ((true) || (false)) && ((1_u32) != 0) && (true) && (true) && (true);
                    {
                        {
                            let len_: usize = (((last1_ as usize)
                                .wrapping_sub(first1_ as usize)
                                .cast_signed()
                                / ::std::mem::size_of::<i32>().cast_signed())
                                as i64) as usize;
                            if len_ != 0 {
                                return !(__memcmp_2(
                                    (first1_).cast_const(),
                                    (first2_).cast_const(),
                                    len_,
                                ) != 0);
                            }
                        }
                        return true;
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_const_char_ptr_const_char_ptr_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        mut first1_: *const libc::c_char,
        mut last1_: *const libc::c_char,
        first2_: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last2_: ParameterObject<RandomAccessIterator<libc::c_char>>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let first2_ = first2_.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last2_ = last2_.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        {
            {
                {
                    let mut d1_: isize =
                        std_ranges___distance_fn::operator_call_2_const_char_ptr_const_char_ptr(
                            LvalueRef::bind(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut distance_12,
                                )),
                            ),
                            LvalueRef::bind(&first1_),
                            LvalueRef::bind(&last1_),
                        );
                    let mut d2_ : i64 = std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_12)) ) , LvalueRef ::bind ( first2_ ) , LvalueRef ::bind ( last2_ ) , ) ;
                    if (d1_) != (d2_ as isize) {
                        return false;
                    };
                    let use_memcmp_: bool =
                        ((true) || (false)) && ((0_u32) != 0) && (true) && (true) && (true);
                    {
                        'loop_: while (first1_) != (last1_) {
                            'for_body: {
                                if !(__invoke_16(
                                    LvalueRef::bind(&mut pred_),
                                    LvalueRef::bind(
                                        (__invoke_14(
                                            LvalueRef::bind(&mut proj1_),
                                            LvalueRef::bind(&(*first1_)),
                                        ))
                                        .as_ptr()
                                            as *const libc::c_char,
                                    ),
                                    LvalueRef::bind(
                                        (__invoke_15(
                                            LvalueRef::bind(&mut proj2_),
                                            LvalueRef::bind(
                                                &mut (*((Indirection::indirection(
                                                    (first2_).bind_lvalue_const(),
                                                ))
                                                .as_ptr()
                                                    as *mut libc::c_char)),
                                            ),
                                        ))
                                        .as_ptr()
                                            as *mut libc::c_char,
                                    ),
                                ) as bool)
                                {
                                    return false;
                                }
                            }
                            {
                                first1_.prefix_inc();
                                &(PrefixIncrement::prefix_increment((first2_).bind_lvalue())
                                    .as_ptr())
                            };
                        }
                        return true;
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_view_char__class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        r2_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        let r1_ = r1_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let r2_ = r2_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        return {
            let __object = &raw const (*this);
            let _first1_: *const libc::c_char =
                std_ranges___access__Begin::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)),
                    ),
                    LvalueRef::bind(r1_),
                );
            let _last1_: *const libc::c_char =
                std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)),
                    ),
                    LvalueRef::bind(r1_),
                );
            let _first2_: *const libc::c_char =
                std_ranges___access__Begin::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _last2_: *const libc::c_char =
                std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _proj1_: std_identity = proj1_;
            let _proj2_: std_identity = proj2_;
            std_ranges___equal_fn :: operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
        };
    }
    pub unsafe fn operator_call_2_int__ref_arr3arr_int__ref_arr3arr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: *mut [i32; 3],
        r2_: *mut [i32; 3],
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        return {
            let __object = &raw const (*this);
            let _first1_: *mut i32 = std_ranges___access__Begin::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)),
                ),
                r1_,
            );
            let _last1_: *mut i32 = std_ranges___access__End::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))),
                r1_,
            );
            let _first2_: *mut i32 = std_ranges___access__Begin::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)),
                ),
                r2_,
            );
            let _last2_: *mut i32 = std_ranges___access__End::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))),
                r2_,
            );
            let _proj1_: std_identity = proj1_;
            let _proj2_: std_identity = proj2_;
            std_ranges___equal_fn :: operator_call_1_int_ptr_int_ptr_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
        };
    }
    pub unsafe fn operator_call_2_class_std_basic_string_view_char__class_std_basic_string_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        r2_: RvalueRef<Vec<libc::c_char>>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        let r1_ = r1_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let r2_ = r2_.as_ptr() as *mut Vec<libc::c_char>;
        {
            temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            return {
                let __object = &raw const (*this);
                let _first1_: *const libc::c_char  = std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( r1_ ) , ) ;
                let _last1_: *const libc::c_char =
                    std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)),
                        ),
                        LvalueRef::bind(r1_),
                    );
                temporary!(
                    __tmp_2,
                    std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_2,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_3,
                    std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_3,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___equal_fn :: operator_call_1_const_char_ptr_const_char_ptr_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , ParameterObject::bind(& mut __tmp_2) , ParameterObject::bind(& mut __tmp_3) , pred_ , _proj1_ , _proj2_ , )
            };
        };
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_char_ptr__ref_class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: LvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
        r2_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___equal_fn;
        let r1_ =  r1_.as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ;
        let r2_ = r2_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        return {
            let __object = &raw const (*this);
            let _first1_: *const libc::c_char  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _last1_: *const libc::c_char  = std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _first2_: *const libc::c_char =
                std_ranges___access__Begin::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _last2_: *const libc::c_char =
                std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _proj1_: std_identity = proj1_;
            let _proj2_: std_identity = proj2_;
            std_ranges___equal_fn :: operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
        };
    }
}
pub static mut equal_21: std::cell::LazyCell<std_ranges___equal_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___equal_fn>::default() });
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut i_: *const libc::c_char,
        mut s_: *const libc::c_char,
    ) {
        (&raw mut (*this)._M_begin).write(i_);
        (&raw mut (*this)._M_end).write(s_);
        std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_::constructor_1(
            &raw mut (*this)._M_size,
            0_u64,
        );
    }
}
static mut _S_store_size_22: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_ {
    __empty: EmptyObject,
}
impl std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_ {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64) {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > , _M_begin : *const libc::c_char , _M_end : *const libc::c_char , _M_size : std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_ , }
impl std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_begin).write(std::ptr::null());
        (&raw mut (*this)._M_end).write(std::ptr::null());
        std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_::constructor_1(
            &raw mut (*this)._M_size,
            0_u64,
        );
    }
    pub unsafe fn begin_8(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this =  this.as_ptr() as *const std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ;
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this =  this.as_ptr() as *const std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ;
        return (*this)._M_end;
    }
}
pub unsafe fn get_23(
    r_: RvalueRef<
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
    >,
) -> *const libc::c_char {
    let r_ = r_.as_ptr()
        as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_;
    {
        return std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * r_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn get_24(
    r_: RvalueRef<
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
    >,
) -> *const libc::c_char {
    let r_ = r_.as_ptr()
        as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_;
    {
        return std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * r_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___search_fn {
    __empty: EmptyObject,
}
impl std_ranges___search_fn {
    pub unsafe fn operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        mut first1_: *const libc::c_char,
        mut last1_: *const libc::c_char,
        mut first2_: *const libc::c_char,
        mut last2_: *const libc::c_char,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
        let this = this.as_ptr() as *const std_ranges___search_fn;
        if ((first1_) == (last1_)) || ((first2_) == (last2_)) {
            return {
                let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ , first1_ ) ;
                __v
            };
        }
        'loop_: while true {
            'loop_: while true {
                if (first1_) == (last1_) {
                    return {
                        let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ , first1_ ) ;
                        __v
                    };
                }
                if {
                    let _args_1: *const libc::c_char =
                        (__invoke_14(LvalueRef::bind(&mut proj1_), LvalueRef::bind(&(*first1_))))
                            .as_ptr() as *const libc::c_char;
                    let _args_2: *const libc::c_char =
                        (__invoke_14(LvalueRef::bind(&mut proj2_), LvalueRef::bind(&(*first2_))))
                            .as_ptr() as *const libc::c_char;
                    __invoke_17(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                } {
                    break;
                }
                first1_.prefix_inc();
            }
            let mut cur1_: *const libc::c_char = first1_;
            let mut cur2_: *const libc::c_char = first2_;
            'loop_: while true {
                if (*cur2_.prefix_inc()) == (last2_) {
                    return {
                        let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, first1_ ,   * cur1_ .prefix_inc()   ) ;
                        __v
                    };
                }
                if (*cur1_.prefix_inc()) == (last1_) {
                    return {
                        let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, cur1_ , cur1_ ) ;
                        __v
                    };
                }
                if !(({
                    let _args_1: *const libc::c_char =
                        (__invoke_14(LvalueRef::bind(&mut proj1_), LvalueRef::bind(&(*cur1_))))
                            .as_ptr() as *const libc::c_char;
                    let _args_2: *const libc::c_char =
                        (__invoke_14(LvalueRef::bind(&mut proj2_), LvalueRef::bind(&(*cur2_))))
                            .as_ptr() as *const libc::c_char;
                    __invoke_17(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) as bool)
                {
                    first1_.prefix_inc();
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_char_ptr__class_std_basic_string_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: RvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
        r2_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
        let this = this.as_ptr() as *const std_ranges___search_fn;
        let r1_ =  r1_.as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ;
        let r2_ = r2_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        return {
            let __object = &raw const (*this);
            let _first1_: *const libc::c_char  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _last1_: *const libc::c_char  = std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( r1_ ) , ) ;
            let _first2_: *const libc::c_char =
                std_ranges___access__Begin::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _last2_: *const libc::c_char =
                std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)),
                    ),
                    LvalueRef::bind(r2_),
                );
            let _proj1_: std_identity = proj1_;
            let _proj2_: std_identity = proj2_;
            std_ranges___search_fn :: operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , _first1_ , _last1_ , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
        };
    }
}
pub static mut search_25: std::cell::LazyCell<std_ranges___search_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___search_fn>::default() });
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn operator_literal_sv_27(
    mut chars: *const libc::c_char,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, chars, n);
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__
{
    pub value:
        *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
}
impl std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_construct_1_class_std_ranges_subrange_const_char_ptr_ ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; let args =  args.as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  ; ( * this ) . _M_payload . value =  Box::leak(Box::new(  * args   )) as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_   ;
( * this ) . _M_engaged = true ;
} }
impl Default for std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , }
impl std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; return ( * this ) . _M_payload . _M_engaged ;
} pub unsafe fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > { let this =  this.as_ptr() as *const std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; return LvalueRef ::bind ( & mut ( * ( * this ) . _M_payload . _M_payload . value ) ) ;
} pub unsafe fn _M_reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . _M_payload . _M_payload . value = std::ptr::null_mut() ;
( * this ) . _M_payload . _M_engaged = false ;
} }
impl Destructible for std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , } } } }
pub static mut __is_span_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_char_ {
    _M_value: libc::c_char,
}
impl std_ranges___detail___box_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges___detail___box_char_;
        return &mut (*this)._M_value;
    }
}
impl Default for std_ranges___detail___box_char_ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail___box_char_ {
                _M_value: (0 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_char_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_char__>,
    _M_value: std_ranges___detail___box_char_,
}
impl std_ranges_single_view_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn begin_5(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_10(LvalueRef::bind(this));
    }
    pub unsafe fn end_7(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_10(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges___detail___box_char_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
}
impl Default for std_ranges_single_view_char_ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_char_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_char__>::default(),
                ),
                _M_value: <std_ranges___detail___box_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_long_long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_unsigned_long_long_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_long_long__long_long___Sentinel {
    _M_bound: i64,
}
impl std_ranges_iota_view_long_long__long_long___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_long_long__long_long___Sentinel {
    fn default() -> Self {
        unsafe { std_ranges_iota_view_long_long__long_long___Sentinel { _M_bound: 0_i64 } }
    }
}
pub unsafe fn operator_cmp_29(
    x_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_long_long__long_long___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_long_long__long_long___Iterator;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value),
        &((*y_)._M_value),
    ));
}
pub unsafe fn operator_sub_30(
    x_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
) -> i128 {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_long_long__long_long___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_long_long__long_long___Iterator;
    {
        {
            return ((*x_)._M_value as i128) - ((*y_)._M_value as i128);
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_long_long__long_long___Iterator {
    pub __base: EmptyBase<std_ranges___detail___iota_view_iter_cat_long_long_>,
    _M_value: i64,
}
impl std_ranges_iota_view_long_long__long_long___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: i64) {
        (&raw mut (*this)._M_value).write(value_);
    }
}
impl IteratorTraits for std_ranges_iota_view_long_long__long_long___Iterator {
    type DifferenceType = i128;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
impl Default for std_ranges_iota_view_long_long__long_long___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_long_long__long_long___Iterator {
                __base: EmptyBase::new(
                    <std_ranges___detail___iota_view_iter_cat_long_long_>::default(),
                ),
                _M_value: 0_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_long_long__long_long_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__>,
    _M_value: i64,
    _M_bound: i64,
}
impl std_ranges_iota_view_long_long__long_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value_: i64, mut bound_: i64) {
        (&raw mut (*this)._M_value).write(value_);
        (&raw mut (*this)._M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_long_long__long_long___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_long_long__long_long_;
        return {
            let mut __v: std_ranges_iota_view_long_long__long_long___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_long_long__long_long___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_value,
            );
            __v
        };
    }
    pub unsafe fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_long_long__long_long___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_long_long__long_long_;
        return {
            let mut __v: std_ranges_iota_view_long_long__long_long___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_long_long__long_long___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_bound,
            );
            __v
        };
    }
}
impl Default for std_ranges_iota_view_long_long__long_long_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_long_long__long_long_ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__ >::default() ) , _M_value : 0_i64 , _M_bound : 0_i64 , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
                _M_bound: 0_u64,
            }
        }
    }
}
pub unsafe fn operator_cmp_31(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr()
        as *const std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator;
    let y_ = y_.as_ptr()
        as *const std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value),
        &((*y_)._M_value),
    ));
}
pub unsafe fn operator_sub_32(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
) -> i128 {
    let x_ = x_.as_ptr()
        as *const std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator;
    let y_ = y_.as_ptr()
        as *const std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator;
    {
        {
            return if ((*y_)._M_value) > ((*x_)._M_value) {
                -((((*y_)._M_value).wrapping_sub((*x_)._M_value)) as i128)
            } else {
                (((*x_)._M_value).wrapping_sub((*y_)._M_value)) as i128
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
    pub __base: EmptyBase<std_ranges___detail___iota_view_iter_cat_unsigned_long_long_>,
    _M_value: u64,
}
impl std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: u64) {
        (&raw mut (*this)._M_value).write(value_);
    }
}
impl IteratorTraits for std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
    type DifferenceType = i128;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
impl Default for std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
                __base: EmptyBase::new(
                    <std_ranges___detail___iota_view_iter_cat_unsigned_long_long_>::default(),
                ),
                _M_value: 0_u64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ {
    pub __base: EmptyBase<
        std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__,
    >,
    _M_value: u64,
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value_: u64, mut bound_: u64) {
        (&raw mut (*this)._M_value).write(value_);
        (&raw mut (*this)._M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this =
            this.as_ptr() as *const std_ranges_iota_view_unsigned_long_long__unsigned_long_long_;
        return {
            let mut __v: std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_value,
            );
            __v
        };
    }
    pub unsafe fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this =
            this.as_ptr() as *const std_ranges_iota_view_unsigned_long_long__unsigned_long_long_;
        return {
            let mut __v: std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_bound,
            );
            __v
        };
    }
}
impl Default for std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ >::default() ) , _M_value : 0_u64 , _M_bound : 0_u64 , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Iota {
    __empty: EmptyObject,
}
impl std_ranges_views__Iota {
    pub unsafe fn operator_call_2_long_long_long_long(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i64>,
        f_: RvalueRef<i64>,
    ) -> std_ranges_iota_view_long_long__long_long_ {
        let this = this.as_ptr() as *const std_ranges_views__Iota;
        let e_ = e_.as_ptr() as *mut i64;
        let f_ = f_.as_ptr() as *mut i64;
        return {
            let mut __v: std_ranges_iota_view_long_long__long_long_ =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_long_long__long_long_::constructor_3(&raw mut __v, *e_, *f_);
            __v
        };
    }
}
pub static mut iota_33: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_arg).write(*arg_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ > , pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn operator_call_2_class_std_basic_string_view_char_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_;
        let r_ = r_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        return {
            temporary!(__tmp_4: std_ranges_views__Take = ZeroInitialization::zero_init());
            std_ranges_views__Take::operator_call_1_class_std_basic_string_view_char__long(
                LvalueRef::bind(&(*(temporary!(__tmp_4 = <std_ranges_views__Take>::default())))),
                RvalueRef::bind(r_),
                (*this)._M_arg as i64,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{
    __empty: EmptyObject,
}
pub unsafe fn operator_bitor_35(
    r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let r_ = r_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let self__ =
        self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_basic_string_view_char_ ( LvalueRef::bind(&raw const ( * self__ ) ) , RvalueRef ::bind ( r_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_;
        let args_ = args_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub __base : std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >, ) { let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() ); std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} pub unsafe fn operator_assign_6 ( this: LvalueRef<Self> , mut val_ : std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ , ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_construct_1_class_std_ranges_subrange_const_char_ptr_ ( LvalueRef::bind(&raw mut ( * this ) . __base . _M_payload ) , RvalueRef ::bind ( & mut val_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; return std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_is_engaged ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
} pub unsafe fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; return LvalueRef ::bind (  (std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_   ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; let other_ =  other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; if   (  other_   ) != ( ( this ) .cast_const() )   { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__  ; std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { __base : <std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , } } } }
pub static mut __is_empty_view_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_37: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_iota_view_38: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_arity_39: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_40: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Take {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Take {
    pub unsafe fn operator_call_1_class_std_basic_string_view_char__long(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut n_: i64,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_ranges_views__Take;
        let r_ = r_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            {
                {
                    temporary!(__tmp_6: i64 = ZeroInitialization::zero_init());
                    n_ =   * match ( temporary!(__tmp_6 =   std_ranges___distance_fn :: operator_call_3_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_12)) ) , LvalueRef ::bind ( r_ ) , ) as i64   ) as *const i64  ,) { (tmp_5_,) => { {let __a: *const _ =  tmp_5_  ; let __b: *const _ =  & mut n_  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } }
                };
                let mut begin_ : *const libc::c_char = std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( r_ ) , ) ;
                let mut end_: *const libc::c_char = begin_.offset((n_) as isize);
                {
                    {
                        return {
                            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                                ZeroInitialization::zero_init();
                            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                                &raw mut __v,
                                begin_,
                                end_,
                            );
                            __v
                        };
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut take_41: std::cell::LazyCell<std_ranges_views__Take> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Take>::default() });
pub unsafe fn operator_eq_42(
    x_: LvalueRef<Const<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator >>,
    y_: LvalueRef<Const<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  ;
    let y_ =  y_.as_ptr() as *const std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  ;
    return (((*x_)._M_cur) == ((*y_)._M_cur))
        && (((*x_)._M_trailing_empty as i32) == ((*y_)._M_trailing_empty as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator { _M_parent : *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ , _M_cur : *const libc::c_char , _M_next : std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ , _M_trailing_empty : bool , }
impl std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_parent).write(std::ptr::null_mut());
        (&raw mut (*this)._M_cur).write(std::ptr::null());
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_1(&raw mut (*this)._M_next) ;
        (&raw mut (*this)._M_trailing_empty).write(false);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut parent_: *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___,
        mut current_: *const libc::c_char,
        mut next_: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
    ) {
        (&raw mut (*this)._M_parent).write(parent_);
        (&raw mut (*this)._M_cur).write(current_);
        (&raw mut (*this)._M_next).write(next_);
        (&raw mut (*this)._M_trailing_empty).write(false);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
        let this =  this.as_ptr() as *const std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  ;
        return {
            let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ( * this ) . _M_cur , std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , ) ) ;
            __v
        };
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator,
    > {
        let this =  this.as_ptr() as *mut std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  ;
        ( * this ) . _M_cur = std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , ) ;
        if ((*this)._M_cur)
            != (std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))),
                LvalueRef::bind(&mut (*(*this)._M_parent)._M_base),
            ))
        {
            ( * this ) . _M_cur = std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , ) ;
            if ((*this)._M_cur)
                == (std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)),
                    ),
                    LvalueRef::bind(&mut (*(*this)._M_parent)._M_base),
                ))
            {
                (*this)._M_trailing_empty = true;
                (*this)._M_next = {
                    let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                    std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ( * this ) . _M_cur , ( * this ) . _M_cur ) ;
                    __v
                };
            } else {
                (*this)._M_next = {
                    let _it_: *const libc::c_char = (*this)._M_cur;
                    std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::_M_find_next ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) ) , _it_ , )
                };
            }
        } else {
            (*this)._M_trailing_empty = false;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator
{
    type DifferenceType = i64;
    type ValueType =
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_;
    type Pointer = ();
    type Reference =
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel
{
    _M_end: *const libc::c_char,
}
impl std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel
{
    fn default() -> Self {
        unsafe {
            std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel { _M_end : std::ptr::null() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ > , _M_base : std_basic_string_view_char__std_char_traits_char__ , _M_pattern : std_basic_string_view_char__std_char_traits_char__ , _M_cached_begin : std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , }
impl std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut base_: std_basic_string_view_char__std_char_traits_char__ , mut pattern_: std_basic_string_view_char__std_char_traits_char__ , ) { (&raw mut (*this)._M_base).write(base_ ); (&raw mut (*this)._M_pattern).write(pattern_ ); (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator { let this =  this.as_ptr() as *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___  ; if ! ( std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::to_bool ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) ) {   { let _val_: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  =   { let __object = this ; let _it_: *const libc::c_char  = std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ; std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::_M_find_next ( LvalueRef::bind(__object) , _it_ , ) }   ; std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ :: operator_assign_6 ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , _val_ , ) }   ;
} return { let mut __v: std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  = ZeroInitialization::zero_init(); std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ,   * ((std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ :: operator_deref_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , ) ).as_ptr() as *mut std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ )   ) ;
__v } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator { let this =  this.as_ptr() as *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___  ; { return { let mut __v: std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  = ZeroInitialization::zero_init(); std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , { let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_1(&raw mut __v) ;
__v } ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn _M_find_next ( this: LvalueRef<Self> , mut it_ : *const libc::c_char , ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ { let this =  this.as_ptr() as *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___  ; let mut __decomp_43 : std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ = { temporary!(__tmp_7: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut search_25)) ; temporary!(__tmp_7, std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __tmp_7, it_ , std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ); let _r2_: *mut std_basic_string_view_char__std_char_traits_char__  = & mut ( * this ) . _M_pattern ; std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_const_char_ptr__class_std_basic_string_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_7 ) , LvalueRef ::bind ( _r2_ ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } ;
;
let mut __b : *const libc::c_char = get_23 ( RvalueRef ::bind ( & mut __decomp_43 ) , ) ;
;
let mut __e : *const libc::c_char = get_24 ( RvalueRef ::bind ( & mut __decomp_43 ) , ) ;
;
;
if (   ( __b ) != ( std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )   ) && ( std_ranges___access__Empty :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_8)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_pattern ) , ) ) { __b .prefix_inc() ;
__e .prefix_inc() ;
} return { let mut __v: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, __b , __e ) ;
__v } ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pattern).write(( * _a0 ) . _M_pattern ); std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::constructor_2(&raw mut (*this)._M_cached_begin, LvalueRef::bind(& ( * _a0 ) . _M_cached_begin )) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pattern).write(( * _a0 ) . _M_pattern ); std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
impl Default for std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { fn default() -> Self { unsafe { std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { __base : EmptyBase::new ( <std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ >::default() ) , _M_base : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pattern : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_cached_begin : <std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , } } } }
pub static mut _S_arity_44: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Split {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Split {
    pub unsafe fn operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___,
        r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        f_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Split;
        let r_ = r_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let f_ = f_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::constructor_2(__return,   * r_   ,   * f_   ) ;
        return;
    }
}
pub static mut split_45: std::cell::LazyCell<std_ranges_views__Split> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Split>::default() });
pub static mut elements_46: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_47: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_8: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_11: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object =
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut equal_21));
                temporary!(__tmp_8 = operator_literal_sv_27(c"abc".as_ptr(), 3_usize,));
                temporary!(__tmp_9 = operator_literal_sv_27(c"abc".as_ptr(), 3_usize,));
                std_ranges___equal_fn :: operator_call_2_class_std_basic_string_view_char__class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_8 ) , RvalueRef ::bind ( & mut __tmp_9 ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32,
            ({
                let __object =
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut equal_21));
                temporary!(__tmp_10 = operator_literal_sv_27(c"abc".as_ptr(), 3_usize,));
                temporary!(__tmp_11 = operator_literal_sv_27(c"abd".as_ptr(), 3_usize,));
                std_ranges___equal_fn :: operator_call_2_class_std_basic_string_view_char__class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_10 ) , RvalueRef ::bind ( & mut __tmp_11 ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32,
        )
    };
    let mut a: [i32; 3] = [1, 2, 3];
    let mut b: [i32; 3] = [1, 2, 3];
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     std_ranges___equal_fn :: operator_call_2_int__ref_arr3arr_int__ref_arr3arr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut equal_21)) ) , & mut a , & mut b , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) as i32     , ) ;
    {
        temporary!(__tmp_13: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_14: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_12: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let __object =
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut equal_21));
                temporary!(
                    __tmp_12 = {
                        temporary!(__tmp_13 = operator_literal_sv_27(c"abc".as_ptr(), 3_usize,));
                        temporary!(
                            __tmp_14 = {
                                temporary!(__tmp_15 = 2);
                                std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_41)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ >()) ) , RvalueRef ::bind ( & mut __tmp_15 ) , )
                            }
                        );
                        operator_bitor_35(
                            RvalueRef::bind(&mut __tmp_13),
                            RvalueRef::bind(&mut __tmp_14),
                        )
                    }
                );
                temporary!(
                    __tmp_16 = std::slice::from_raw_parts(
                        c"ab".as_ptr(),
                        (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std_ranges___equal_fn :: operator_call_2_class_std_basic_string_view_char__class_std_basic_string_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_12 ) , RvalueRef ::bind ( & mut __tmp_16 ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32,
        )
    };
    {
        temporary!(__tmp_17: std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ = { temporary!(__tmp_18: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());temporary!(__tmp_19: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());temporary!(__tmp_17,   { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut split_45)) ; temporary!(__tmp_18 = operator_literal_sv_27 ( c"a,b,c" .as_ptr() , 5_usize , ) ); temporary!(__tmp_19 = operator_literal_sv_27 ( c"," .as_ptr() , 1_usize , ) ); std_ranges_views__Split :: operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_ ( LvalueRef::bind(__object) , &raw mut __tmp_17 , RvalueRef ::bind ( & mut __tmp_18 ) , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   ) } ;
        let mut __begin1 : std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator = std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator = std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::end ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator  = & __begin1 ;
            operator_eq_42(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut w : std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ = std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    temporary!(__tmp_20: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    libc::printf(
                        c"%d".as_ptr() as *const libc::c_char,
                        ({
                            let __object = &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut equal_21,
                            ));
                            temporary!(__tmp_20 = operator_literal_sv_27(c"b".as_ptr(), 1_usize,));
                            std_ranges___equal_fn :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref_class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut w ) , RvalueRef ::bind ( & mut __tmp_20 ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
                        }) as i32,
                    )
                };
            }
            std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::puts(c"".as_ptr());
    let mut i: std_ranges_iota_view_long_long__long_long_ = {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_21 = 0_i64);
            temporary!(__tmp_22 = 10_i64);
            std_ranges_views__Iota::operator_call_2_long_long_long_long(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_33)),
                ),
                RvalueRef::bind(&mut __tmp_21),
                RvalueRef::bind(&mut __tmp_22),
            )
        }
    };
    let mut d: i128 = {
        temporary!(__tmp_23: std_ranges_iota_view_long_long__long_long___Iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_ranges_iota_view_long_long__long_long___Iterator = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_23 = std_ranges_iota_view_long_long__long_long_::end_9(LvalueRef::bind(
                    &raw const i
                ),)
            );
            temporary!(
                __tmp_24 = std_ranges_iota_view_long_long__long_long_::begin(LvalueRef::bind(
                    &raw const i
                ),)
            );
            operator_sub_30(
                LvalueRef::bind(&mut __tmp_23),
                LvalueRef::bind(&mut __tmp_24),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((d) > (0_i128)) as i32,
        d as i32,
    );
    let mut imax: u64 = <u64>::MAX;
    object!(
        j,
        std_ranges_iota_view_unsigned_long_long__unsigned_long_long_::constructor_3(0_u64, imax)
    );
    let mut size: i128 = {
        temporary!(__tmp_25: std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_25 = std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( & mut j ) , ) );
            temporary!(__tmp_26 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( & mut j ) , ) );
            operator_sub_32(
                LvalueRef::bind(&mut __tmp_25),
                LvalueRef::bind(&mut __tmp_26),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((size) > (0_i128)) as i32,
        ((size) == (imax as i128)) as i32,
    );
    let mut half: i128 = ((size) / (2_i128)) + (1_i128);
    libc::printf(
        c"%d %llu\n".as_ptr() as *const libc::c_char,
        ((half) < (size)) as i32,
        half as u64,
    );
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_3);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_4);
    std::cell::LazyCell::force(&*&raw const begin_5);
    std::cell::LazyCell::force(&*&raw const end_6);
    std::cell::LazyCell::force(&*&raw const size_7);
    std::cell::LazyCell::force(&*&raw const empty_8);
    std::cell::LazyCell::force(&*&raw const enable_view_9);
    std::cell::LazyCell::force(&*&raw const enable_view_10);
    std::cell::LazyCell::force(&*&raw const advance_11);
    std::cell::LazyCell::force(&*&raw const distance_12);
    std::cell::LazyCell::force(&*&raw const prev_13);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_18);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_19);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_20);
    std::cell::LazyCell::force(&*&raw const equal_21);
    std::cell::LazyCell::force(&*&raw const _S_store_size_22);
    std::cell::LazyCell::force(&*&raw const search_25);
    std::cell::LazyCell::force(&*&raw const __is_span_28);
    std::cell::LazyCell::force(&*&raw const iota_33);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_36);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_37);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_38);
    std::cell::LazyCell::force(&*&raw const _S_arity_39);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_40);
    std::cell::LazyCell::force(&*&raw const take_41);
    std::cell::LazyCell::force(&*&raw const _S_arity_44);
    std::cell::LazyCell::force(&*&raw const split_45);
    std::cell::LazyCell::force(&*&raw const elements_46);
    std::cell::LazyCell::force(&*&raw const elements_47);
}
