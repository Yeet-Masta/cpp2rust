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
pub struct std_ranges___swap__Swap {
    __empty: u8,
}
impl std_ranges___swap__Swap {
    unsafe fn _S_noexcept_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_back_insert_iterator_class_std_vector_int____ref_class_std_back_insert_iterator_class_std_vector_int____ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_long_ref_long_ref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_int_ref_int_ref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_int_ptrref_const_int_ptrref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref_class_std_vector_class_std_basic_string_char____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class__lambda_at_ranges_algorithms_cpp_80_30__ref_class__lambda_at_ranges_algorithms_cpp_80_30__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_ref_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class__lambda_at_ranges_algorithms_cpp_84_32__ref_class__lambda_at_ranges_algorithms_cpp_84_32__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_char_ref_char_ref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_ranges_iota_view_char__char___Iterator_ref_struct_std_ranges_iota_view_char__char___Iterator_ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_unreachable_sentinel_t_ref_struct_std_unreachable_sentinel_t_ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_false__ref_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_false__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_true__ref_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_true__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___swap__Swap);
        let t_ = (t_.as_ptr() as *mut i32);
        let u_ = (u_.as_ptr() as *mut i32);
        {
            let mut tmp_: i32 = (*t_);
            (*t_) = (*u_);
            (*u_) = tmp_;
        }
    }
}
pub static mut swap_0: std::cell::LazyCell<std_ranges___swap__Swap> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___swap__Swap>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_identity {
    __empty: u8,
}
impl std_identity {
    pub unsafe fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *mut i32);
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_const_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *const i32);
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *const Vec<libc::c_char>);
        return LvalueRef::bind(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_equal_to {
    __empty: u8,
}
impl std_ranges_equal_to {
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_equal_to);
        let t_ = (t_.as_ptr() as *mut i32);
        let u_ = (u_.as_ptr() as *mut i32);
        return ((*t_) == (*u_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_less {
    __empty: u8,
}
impl std_ranges_less {
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *mut i32);
        let u_ = (u_.as_ptr() as *mut i32);
        {
            return ((*t_) < (*u_));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_const_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i32>>,
        u_: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *const i32);
        let u_ = (u_.as_ptr() as *const i32);
        {
            return ((*t_) < (*u_));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_const_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i32>>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *const i32);
        let u_ = (u_.as_ptr() as *mut i32);
        {
            return ((*t_) < (*u_));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *mut i32);
        let u_ = (u_.as_ptr() as *const i32);
        {
            return ((*t_) < (*u_));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<u64>,
        u_: RvalueRef<u64>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *mut u64);
        let u_ = (u_.as_ptr() as *mut u64);
        {
            return ((*t_) < (*u_));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
        u_: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        let u_ = (u_.as_ptr() as *mut Vec<libc::c_char>);
        {
            return libcc2rs::is_lt((StrongOrdering::from((*t_).compare_chars((*u_).chars()))));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
        u_: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        let u_ = (u_.as_ptr() as *const Vec<libc::c_char>);
        {
            return libcc2rs::is_lt((StrongOrdering::from((*t_).compare_chars((*u_).chars()))));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<Vec<libc::c_char>>>,
        u_: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *const Vec<libc::c_char>);
        let u_ = (u_.as_ptr() as *mut Vec<libc::c_char>);
        {
            return libcc2rs::is_lt((StrongOrdering::from((*t_).compare_chars((*u_).chars()))));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<Vec<libc::c_char>>>,
        u_: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *const Vec<libc::c_char>);
        let u_ = (u_.as_ptr() as *const Vec<libc::c_char>);
        {
            return libcc2rs::is_lt((StrongOrdering::from((*t_).compare_chars((*u_).chars()))));
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___iswap__IterSwap {
    __empty: u8,
}
impl std_ranges___iswap__IterSwap {
    unsafe fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref_const_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        e1_: LvalueRef<RandomAccessIterator<i32>>,
        e2_: LvalueRef<RandomAccessIterator<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___iswap__IterSwap);
        let e1_ = (e1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let e2_ = (e2_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            {
                ({
                    let _t_: *mut i32 =
                        &mut (*((Indirection::indirection((e1_).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    let _u_: *mut i32 =
                        &mut (*((Indirection::indirection((e2_).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_ranges___swap__Swap::operator_call_2_int_ref_int_ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut swap_0)),
                        ),
                        LvalueRef::bind(_t_),
                        LvalueRef::bind(_u_),
                    )
                });
            }
        }
    }
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        e1_: RvalueRef<RandomAccessIterator<i32>>,
        e2_: LvalueRef<RandomAccessIterator<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___iswap__IterSwap);
        let e1_ = (e1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let e2_ = (e2_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            {
                ({
                    let _t_: *mut i32 =
                        &mut (*((Indirection::indirection((e1_).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    let _u_: *mut i32 =
                        &mut (*((Indirection::indirection((e2_).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_ranges___swap__Swap::operator_call_2_int_ref_int_ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut swap_0)),
                        ),
                        LvalueRef::bind(_t_),
                        LvalueRef::bind(_u_),
                    )
                });
            }
        }
    }
}
pub static mut iter_swap_1: std::cell::LazyCell<std_ranges___iswap__IterSwap> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___iswap__IterSwap>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unreachable_sentinel_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = (container.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).container_).write((container));
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        let value = (value.as_ptr() as *const i32);
        CxxVector::push_back(((*this).container_).bind_lvalue(), (*value));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_2(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = (container.as_ptr() as *mut CxxVector<i32>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
pub static mut disable_sized_range_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut enable_borrowed_range_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: u8,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_char__char__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ );
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ :: begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_char__char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_char__char_>,
    ) -> std_ranges_iota_view_char__char___Iterator {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_iota_view_char__char_);
        {
            {
                return std_ranges_iota_view_char__char_::begin(LvalueRef::bind(&raw const (*t_)));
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
    __empty: u8,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_char__char__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ );
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ :: end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ );
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_char__char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_char__char_>,
    ) -> std_ranges_iota_view_char__char___Iterator {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_iota_view_char__char_);
        {
            {
                return std_ranges_iota_view_char__char_::end_9(LvalueRef::bind(&raw const (*t_)));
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
    __empty: u8,
}
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                return (*t_).size();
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
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Data {
    __empty: u8,
}
pub static mut begin_5: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_6: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_7: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_8: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_9: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_char__char__ {
    __empty: u8,
}
pub static mut enable_view_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: u8,
}
impl std_ranges___advance_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) {
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            AdditionAssignment::addition_assignment(
                (it_).bind_lvalue(),
                (&(n_ as isize)).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            MoveAssignable::move_assign((it_).bind_lvalue(), (bound_).bind_rvalue()).as_ptr();
        }
    }
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
        bound_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    ) {
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        {
            MoveAssignable::move_assign((it_).bind_lvalue(), (bound_).bind_rvalue()).as_ptr();
        }
    }
}
pub static mut advance_12: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___distance_fn {
    __empty: u8,
}
impl std_ranges___distance_fn {
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<RandomAccessIterator<i32>>>,
        last_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_ranges___distance_fn);
        let first_ = (first_.as_ptr() as *const RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *const RandomAccessIterator<i32>);
        return (({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (last_).bind_lvalue_const(),
                (first_).bind_lvalue_const(),
            );
            __r
        }) as i64);
    }
}
pub static mut distance_13: std::cell::LazyCell<std_ranges___distance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___distance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___next_fn {
    __empty: u8,
}
impl std_ranges___next_fn {
    pub unsafe fn operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        x_: ParameterObject<RandomAccessIterator<i32>>,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let x_ = (x_.as_ptr() as *mut RandomAccessIterator<i32>);
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___next_fn);
        {
            temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_0,
                    Constructor::construct((&raw mut __tmp_0), ((bound_).bind_lvalue_const(),))
                );
                std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_12)) ) , LvalueRef ::bind ( x_ ) , ParameterObject::bind(& mut __tmp_0) , )
            })
        };
        Constructor::construct((__return), ((x_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_3_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        x_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        bound_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    ) {
        let x_ = (x_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let this = (this.as_ptr() as *const std_ranges___next_fn);
        {
            temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_1,
                    Constructor::construct((&raw mut __tmp_1), ((bound_).bind_lvalue_const(),))
                );
                std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_12)) ) , LvalueRef ::bind ( x_ ) , ParameterObject::bind(& mut __tmp_1) , )
            })
        };
        Constructor::construct((__return), ((x_).bind_rvalue(),));
        return;
    }
}
pub static mut next_14: std::cell::LazyCell<std_ranges___next_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___next_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: u8,
}
pub static mut prev_15: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
impl std_ranges_dangling {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator );
        (&raw mut (*this).__empty).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_dangling {
    __empty: u8,
}
pub unsafe fn __invoke_16(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *mut i32);
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_17(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _t_: *mut i32 = args_1;
            let _u_: *mut i32 = args_2;
            std_ranges_less::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_t_),
                LvalueRef::bind(_u_),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_18(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<Const<i32>>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return std_ranges_less::operator_call_1_int_ref_const_int_ref(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_19(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<i32>>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *const i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return std_ranges_less::operator_call_1_const_int_ref_int_ref(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_20(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_equal_to);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _t_: *mut i32 = args_1;
            let _u_: *mut i32 = args_2;
            std_ranges_equal_to::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_t_),
                LvalueRef::bind(_u_),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_21(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_22(f: LvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn() -> i32>);
    {
        return (*f).call();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_23(
    f: LvalueRef<std_identity>,
    args: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *const i32);
    {
        return LvalueRef::bind(
            &(*((std_identity::operator_call_1_const_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *const i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_24(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<i32>>,
    args_2: LvalueRef<Const<i32>>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *const i32);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        return ({
            let _t_: *const i32 = args_1;
            let _u_: *const i32 = args_2;
            std_ranges_less::operator_call_1_const_int_ref_const_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_t_),
                LvalueRef::bind(_u_),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_25(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return ((*f).call(LvalueRef::bind(args)) as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_26(
    f: LvalueRef<std_ranges_less>,
    args_1: RvalueRef<u64>,
    args_2: RvalueRef<u64>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *mut u64);
    let args_2 = (args_2.as_ptr() as *mut u64);
    {
        return ({
            let _t_: *mut u64 = args_1;
            let _u_: *mut u64 = args_2;
            std_ranges_less::operator_call_1_unsigned_long_unsigned_long(
                LvalueRef::bind(&raw const (*f)),
                RvalueRef::bind(_t_),
                RvalueRef::bind(_u_),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_27(
    f: LvalueRef<std_identity>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_class_std_basic_string_char__ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut Vec<libc::c_char>)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_28(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Vec<libc::c_char>>,
    args_2: LvalueRef<Vec<libc::c_char>>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char>);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return ({
            let _t_: *mut Vec<libc::c_char> = args_1;
            let _u_: *mut Vec<libc::c_char> = args_2;
            std_ranges_less :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( _t_ ) , LvalueRef ::bind ( _u_ ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_29(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> bool>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> bool>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return (*f).call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_30(
    f: LvalueRef<*mut FnPtr<Generic>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> bool {
    let f = (f.as_ptr() as *mut *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return reference_wrapper_operator_Call_31(LvalueRef::bind(f), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_32(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return (*f)
            .spec::<fn(LvalueRef<Vec<libc::c_char>>) -> bool>(0)
            .call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_33(
    f: LvalueRef<FnPtr<fn(LvalueRef<Vec<libc::c_char>>)>>,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Vec<libc::c_char>>)>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        (*f).call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_34(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return ((*f).call(LvalueRef::bind(args)) as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_35(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> u64 {
    let f = (f.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return ((*f).call(LvalueRef::bind(args)) as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_36(
    f: LvalueRef<std_identity>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        return LvalueRef::bind(
            &(*((std_identity::operator_call_1_const_class_std_basic_string_char__ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *const Vec<libc::c_char>)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_37(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Vec<libc::c_char>>,
    args_2: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char>);
    let args_2 = (args_2.as_ptr() as *const Vec<libc::c_char>);
    {
        return std_ranges_less :: operator_call_1_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_38(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<Vec<libc::c_char>>>,
    args_2: LvalueRef<Vec<libc::c_char>>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *const Vec<libc::c_char>);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return std_ranges_less :: operator_call_1_const_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_39(
    f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f = (f.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        return ((*f).call(LvalueRef::bind(args)) as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_40(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<Vec<libc::c_char>>>,
    args_2: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *const Vec<libc::c_char>);
    let args_2 = (args_2.as_ptr() as *const Vec<libc::c_char>);
    {
        return ({
            let _t_: *const Vec<libc::c_char> = args_1;
            let _u_: *const Vec<libc::c_char> = args_2;
            std_ranges_less :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( _t_ ) , LvalueRef ::bind ( _u_ ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __is_normal_iterator_41: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_normal_iterator_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_iterator_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_iterator_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_move_iterator_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____
{
    pub in_: RandomAccessIterator<i32>,
    pub out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
}pub unsafe fn __copy_or_move_46 ( first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
    let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
    let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        {
            {
                {
                    {
                        {
                            {}
                        }
                        {
                            let mut n_: isize = {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (last_).bind_lvalue_const(),
                                    (first_).bind_lvalue_const(),
                                );
                                __r
                            };
                            'loop_: while ((n_) > (0_isize)) {
                                'for_body: {
                                    {
                                        std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                                    }
                                    PrefixIncrement::prefix_increment((first_).bind_lvalue())
                                        .as_ptr();
                                    std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_inc_5 ( LvalueRef::bind(&raw mut result_ ) , ) ;
                                }
                                n_.prefix_dec();
                            }
                        }
                        return {
                            let mut __v: std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                            {
                                Constructor::construct(
                                    (&raw mut (*&raw mut __v).in_),
                                    ((first_).bind_rvalue(),),
                                );
                                (&raw mut (*&raw mut __v).out).write(result_);
                            };
                            __v
                        };
                    }
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___copy_fn {
    __empty: u8,
}
impl std_ranges___copy_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___copy_fn);
        {
            temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_2,
                    Constructor::construct((&raw mut __tmp_2), ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_3,
                    Constructor::construct((&raw mut __tmp_3), ((last_).bind_rvalue(),))
                );
                __copy_or_move_46(
                    ParameterObject::bind(&mut __tmp_2),
                    ParameterObject::bind(&mut __tmp_3),
                    result_,
                )
            });
        };
    }
}
pub static mut copy_47: std::cell::LazyCell<std_ranges___copy_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___copy_fn>::default() });
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, i_: ParameterObject<RandomAccessIterator<i32> >, s_: ParameterObject<RandomAccessIterator<i32> >, ) { let i_ = (i_.as_ptr() as *mut RandomAccessIterator<i32> ); let s_ = (s_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); Constructor::construct((&raw mut (*this)._M_begin), ((i_ ).bind_rvalue(),)) ;
Constructor::construct((&raw mut (*this)._M_end), ((s_ ).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_48: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_
{
    __empty: u8,
}
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_ { pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64 , ) { (&raw mut (*this).__empty).write(0); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub __base : std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ , _M_begin : RandomAccessIterator<i32> , _M_end : RandomAccessIterator<i32> , _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_ , }
impl Upcast<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__> for std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { unsafe fn upcast(__p: *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ) -> *mut std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ ) } }
impl Downcast<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_> for std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ ) -> *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  { (derived_ptr!(__p, std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_, __base) as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ) } }
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); (&raw mut (*this)._M_begin).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<i32> , ) { let this = (this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ); Constructor::construct((__return), ((& ( * this ) . _M_begin ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<i32> , ) { let this = (this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ); Constructor::construct((__return), ((& ( * this ) . _M_end ).bind_lvalue_const(),)) ;
return ;
;
} }
pub unsafe fn get_49(
    __return: *mut RandomAccessIterator<i32>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ = (r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
    {
        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ :: begin_8 ( LvalueRef::bind(&raw const ( * r_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn get_50(
    __return: *mut RandomAccessIterator<i32>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ = (r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
    {
        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ :: end ( LvalueRef::bind(&raw const ( * r_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___find_if_fn {
    __empty: u8,
}
impl std_ranges___find_if_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        first_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        mut pred_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> bool>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        )) && (!(__invoke_29(
            LvalueRef::bind(&mut pred_),
            LvalueRef::bind(
                ((__invoke_27(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>)),
                    ),
                ))
                .as_ptr() as *mut Vec<libc::c_char>),
            ),
        ) as bool))
        {
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_algorithms_cpp_80_30__(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        first_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        mut pred_: *mut FnPtr<Generic>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        )) && (!(__invoke_30(
            LvalueRef::bind(&mut pred_),
            LvalueRef::bind(
                ((__invoke_27(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>)),
                    ),
                ))
                .as_ptr() as *mut Vec<libc::c_char>),
            ),
        ) as bool))
        {
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        r_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
        mut pred_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> bool>,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        {
            temporary!(__tmp_4: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_5: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_4, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_4 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_5, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_5 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_4) , ParameterObject::bind(& mut __tmp_5) , pred_ .move_from() , proj_ , )
            })
        };
        return;
    }
}
pub static mut find_if_51: std::cell::LazyCell<std_ranges___find_if_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___find_if_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub in1: RandomAccessIterator<i32>,
    pub in2: RandomAccessIterator<i32>,
}
impl std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).in1).write(RandomAccessIterator::default() ); (&raw mut (*this).in2).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___mismatch_fn {
    __empty: u8,
}
impl std_ranges___mismatch_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___mismatch_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) && (({
            let _args_1: *mut i32 = ((__invoke_16(
                LvalueRef::bind(&mut proj1_),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            ))
            .as_ptr() as *mut i32);
            let _args_2: *mut i32 = ((__invoke_16(
                LvalueRef::bind(&mut proj2_),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                ),
            ))
            .as_ptr() as *mut i32);
            __invoke_20(
                LvalueRef::bind(&mut pred_),
                LvalueRef::bind(_args_1),
                LvalueRef::bind(_args_2),
            )
        }) as bool)
        {
            PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
        }
        return {
            let mut __v: std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            {
                Constructor::construct((&raw mut (*&raw mut __v).in1), ((first1_).bind_rvalue(),));
                Constructor::construct((&raw mut (*&raw mut __v).in2), ((first2_).bind_rvalue(),));
            };
            __v
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = (this.as_ptr() as *const std_ranges___mismatch_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_6,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_6,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_7,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_7,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_8,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_8,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_9,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_9,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___mismatch_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_6) , ParameterObject::bind(& mut __tmp_7) , ParameterObject::bind(& mut __tmp_8) , ParameterObject::bind(& mut __tmp_9) , pred_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut mismatch_52: std::cell::LazyCell<std_ranges___mismatch_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___mismatch_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___search_fn {
    __empty: u8,
}
impl std_ranges___search_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___search_fn);
        if (Cpp17EqualityComparable::is_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) || (Cpp17EqualityComparable::is_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) {
            {
                temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_10, Constructor::construct((&raw mut __tmp_10), ((first1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_11, Constructor::construct((&raw mut __tmp_11), ((first1_ ).bind_lvalue_const(),)) )) ) ;
                    __v
                };
            };
        }
        'loop_: while true {
            'loop_: while true {
                if Cpp17EqualityComparable::is_equal(
                    (first1_).bind_lvalue_const(),
                    (last1_).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        return {
                            let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_12, Constructor::construct((&raw mut __tmp_12), ((first1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_13, Constructor::construct((&raw mut __tmp_13), ((first1_ ).bind_lvalue_const(),)) )) ) ;
                            __v
                        };
                    };
                }
                if ({
                    let _args_1: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj1_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((first1_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    let _args_2: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj2_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((first2_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    __invoke_20(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) {
                    break;
                }
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            }
            object!(cur1_, (RandomAccessIterator<i32>), |cur1_| {
                Constructor::construct((cur1_), ((first1_).bind_lvalue_const(),))
            });
            object!(cur2_, (RandomAccessIterator<i32>), |cur2_| {
                Constructor::construct((cur2_), ((first2_).bind_lvalue_const(),))
            });
            'loop_: while true {
                if Cpp17EqualityComparable::is_equal(
                    (PrefixIncrement::prefix_increment((&mut cur2_).bind_lvalue()).as_ptr())
                        .bind_lvalue_const(),
                    (last2_).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        return {
                            let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_14, Constructor::construct((&raw mut __tmp_14), ((first1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_15, Constructor::construct((&raw mut __tmp_15), ((PrefixIncrement::prefix_increment((& mut cur1_ ).bind_lvalue()).as_ptr() ).bind_lvalue_const(),)) )) ) ;
                            __v
                        };
                    };
                }
                if Cpp17EqualityComparable::is_equal(
                    (PrefixIncrement::prefix_increment((&mut cur1_).bind_lvalue()).as_ptr())
                        .bind_lvalue_const(),
                    (last1_).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        return {
                            let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_16, Constructor::construct((&raw mut __tmp_16), ((& mut cur1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_17, Constructor::construct((&raw mut __tmp_17), ((& mut cur1_ ).bind_lvalue_const(),)) )) ) ;
                            __v
                        };
                    };
                }
                if !(({
                    let _args_1: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj1_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut cur1_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    let _args_2: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj2_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut cur2_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    __invoke_20(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) as bool)
                {
                    PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: RvalueRef<CxxVector<i32> >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = (this.as_ptr() as *const std_ranges___search_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_18,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_18,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_19,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_19,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_20,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_20,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_21,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_21,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___search_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_18) , ParameterObject::bind(& mut __tmp_19) , ParameterObject::bind(& mut __tmp_20) , ParameterObject::bind(& mut __tmp_21) , pred_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut search_53: std::cell::LazyCell<std_ranges___search_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___search_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___adjacent_find_fn {
    __empty: u8,
}
impl std_ranges___adjacent_find_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_ranges_equal_to(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut pred_: std_ranges_equal_to,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___adjacent_find_fn);
        if Cpp17EqualityComparable::is_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            Constructor::construct((__return), ((first_).bind_rvalue(),));
            return;
        }
        object!(next_, (RandomAccessIterator<i32>), |next_| {
            Constructor::construct((next_), ((first_).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (PrefixIncrement::prefix_increment((&mut next_).bind_lvalue()).as_ptr())
                .bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    let _args_1: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((first_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    let _args_2: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut next_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    __invoke_20(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) {
                    Constructor::construct((__return), ((first_).bind_rvalue(),));
                    return;
                }
            }
            CopyAssignable::copy_assign((first_).bind_lvalue(), (&mut next_).bind_lvalue_const())
                .as_ptr();
        }
        Constructor::construct((__return), ((&mut next_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_struct_std_identity_struct_std_ranges_equal_to(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        mut pred_: std_ranges_equal_to,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___adjacent_find_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_22,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_22,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_23,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_23,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___adjacent_find_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_ranges_equal_to ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_22) , ParameterObject::bind(& mut __tmp_23) , pred_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut adjacent_find_54: std::cell::LazyCell<std_ranges___adjacent_find_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___adjacent_find_fn>::default() });
pub unsafe fn __make_comp_proj_55(
    comp_: LvalueRef<std_ranges_less>,
    proj_: LvalueRef<std_identity>,
) -> FnPtr<Generic> {
    let comp_ = (comp_.as_ptr() as *mut std_ranges_less);
    let proj_ = (proj_.as_ptr() as *mut std_identity);
    return lambda!(
        Generic,
        {
            let comp_: *mut std_ranges_less = comp_;
            let proj_: *mut std_identity = proj_;
        },
        |lhs_: LvalueRef<i32>, rhs_: LvalueRef<i32>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *mut i32);
            let rhs_ = (rhs_.as_ptr() as *mut i32);
            return ({
                let _args_1: *mut i32 =
                    ((__invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *mut i32);
                let _args_2: *mut i32 =
                    ((__invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *mut i32);
                __invoke_17(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<Vec<libc::c_char>>, rhs_: LvalueRef<Vec<libc::c_char>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *mut Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *mut Vec<libc::c_char>);
            return ({
                let _args_1: *mut Vec<libc::c_char> =
                    ((__invoke_27(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *mut Vec<libc::c_char>);
                let _args_2: *mut Vec<libc::c_char> =
                    ((__invoke_27(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *mut Vec<libc::c_char>);
                __invoke_28(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<Vec<libc::c_char>>, rhs_: LvalueRef<Const<Vec<libc::c_char>>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *mut Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *const Vec<libc::c_char>);
            return ({
                let _args_1: *mut Vec<libc::c_char> =
                    ((__invoke_27(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *mut Vec<libc::c_char>);
                let _args_2: *const Vec<libc::c_char> =
                    ((__invoke_36(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *const Vec<libc::c_char>);
                __invoke_37(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<Const<Vec<libc::c_char>>>, rhs_: LvalueRef<Vec<libc::c_char>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *const Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *mut Vec<libc::c_char>);
            return ({
                let _args_1: *const Vec<libc::c_char> =
                    ((__invoke_36(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *const Vec<libc::c_char>);
                let _args_2: *mut Vec<libc::c_char> =
                    ((__invoke_27(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *mut Vec<libc::c_char>);
                __invoke_38(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<i32>, rhs_: LvalueRef<Const<i32>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *mut i32);
            let rhs_ = (rhs_.as_ptr() as *const i32);
            return ({
                let _args_1: *mut i32 =
                    ((__invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *mut i32);
                let _args_2: *const i32 =
                    ((__invoke_23(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *const i32);
                __invoke_18(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<Const<i32>>, rhs_: LvalueRef<i32>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *const i32);
            let rhs_ = (rhs_.as_ptr() as *mut i32);
            return ({
                let _args_1: *const i32 =
                    ((__invoke_23(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *const i32);
                let _args_2: *mut i32 =
                    ((__invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *mut i32);
                __invoke_19(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<Const<Vec<libc::c_char>>>,
         rhs_: LvalueRef<Const<Vec<libc::c_char>>>|
         -> bool {
            let lhs_ = (lhs_.as_ptr() as *const Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *const Vec<libc::c_char>);
            return ({
                let _args_1: *const Vec<libc::c_char> =
                    ((__invoke_36(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *const Vec<libc::c_char>);
                let _args_2: *const Vec<libc::c_char> =
                    ((__invoke_36(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *const Vec<libc::c_char>);
                __invoke_40(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        },
        |lhs_: LvalueRef<Const<i32>>, rhs_: LvalueRef<Const<i32>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *const i32);
            let rhs_ = (rhs_.as_ptr() as *const i32);
            return ({
                let _args_1: *const i32 =
                    ((__invoke_23(LvalueRef::bind(proj_), LvalueRef::bind(lhs_))).as_ptr()
                        as *const i32);
                let _args_2: *const i32 =
                    ((__invoke_23(LvalueRef::bind(proj_), LvalueRef::bind(rhs_))).as_ptr()
                        as *const i32);
                __invoke_24(
                    LvalueRef::bind(comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            });
        }
    );
}
pub unsafe fn __make_comp_proj_56(
    comp_: LvalueRef<std_ranges_less>,
    proj_: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
) -> FnPtr<Generic> {
    let comp_ = (comp_.as_ptr() as *mut std_ranges_less);
    let proj_ = (proj_.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
    return lambda!(
        Generic,
        {
            let comp_: *mut std_ranges_less = comp_;
            let proj_: *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize> = proj_;
        },
        |lhs_: LvalueRef<Vec<libc::c_char>>, rhs_: LvalueRef<Vec<libc::c_char>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *mut Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *mut Vec<libc::c_char>);
            return {
                temporary!(__tmp_24: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_25: u64 = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_24 = __invoke_25(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_25 = __invoke_25(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_26(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_24),
                        RvalueRef::bind(&mut __tmp_25),
                    )
                })
            };
        },
        |lhs_: LvalueRef<Vec<libc::c_char>>, rhs_: LvalueRef<Const<Vec<libc::c_char>>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *mut Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *const Vec<libc::c_char>);
            return {
                temporary!(__tmp_26: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_27: u64 = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_26 = __invoke_25(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_27 = __invoke_35(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_26(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_26),
                        RvalueRef::bind(&mut __tmp_27),
                    )
                })
            };
        },
        |lhs_: LvalueRef<Const<Vec<libc::c_char>>>, rhs_: LvalueRef<Vec<libc::c_char>>| -> bool {
            let lhs_ = (lhs_.as_ptr() as *const Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *mut Vec<libc::c_char>);
            return {
                temporary!(__tmp_28: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_29: u64 = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_28 = __invoke_35(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_29 = __invoke_25(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_26(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_28),
                        RvalueRef::bind(&mut __tmp_29),
                    )
                })
            };
        },
        |lhs_: LvalueRef<Const<Vec<libc::c_char>>>,
         rhs_: LvalueRef<Const<Vec<libc::c_char>>>|
         -> bool {
            let lhs_ = (lhs_.as_ptr() as *const Vec<libc::c_char>);
            let rhs_ = (rhs_.as_ptr() as *const Vec<libc::c_char>);
            return {
                temporary!(__tmp_30: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_31: u64 = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_30 = __invoke_35(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_31 = __invoke_35(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_26(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_30),
                        RvalueRef::bind(&mut __tmp_31),
                    )
                })
            };
        }
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__ {
    pub in_: std_ranges_dangling,
    pub fun: FnPtr<fn(LvalueRef<Vec<libc::c_char>>)>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ { pub in_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator , pub fun : FnPtr<fn(LvalueRef<Vec<libc::c_char> >,)> , }
impl std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ { pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_1(&raw mut (*this).in_) ;
(&raw mut (*this).fun).write(FnPtr::<fn(LvalueRef<Vec<libc::c_char> >,)>::new ( | x: LvalueRef<Vec<libc::c_char> >, | { unsafe { let x = (x.as_ptr() as *mut Vec<libc::c_char> ); {let __s = ::std::slice::from_raw_parts((c"!" .as_ptr() ), libc::strlen((c"!" .as_ptr() ))).to_vec(); (( * x ) ).append_chars(&__s);} ;
} } ) ); } pub unsafe fn to_std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15___2_struct_std_ranges_dangling_class__lambda_at_ranges_algorithms_cpp_81_15_ ( this: RvalueRef<Self> , ) -> std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__ { let this = (this.as_ptr() as *mut std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ ); return { let mut __v: std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__  = ZeroInitialization::zero_init(); { std_ranges_dangling::constructor_2_1(&raw mut (*&raw mut __v).in_, RvalueRef::bind(& mut ( * this ) . in_ )) ;
(&raw mut (*&raw mut __v).fun).write(( * this ) . fun .move_from() ) ;
} ;
__v } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___for_each_fn {
    __empty: u8,
}
impl std_ranges___for_each_fn {
    pub unsafe fn operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_ ( this: LvalueRef<Const<Self>> , mut first_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator , mut last_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator , mut f_ : FnPtr<fn(LvalueRef<Vec<libc::c_char> >,)> , mut proj_ : std_identity , ) -> std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__{
        let this = (this.as_ptr() as *const std_ranges___for_each_fn);
        'loop_: while !({
            let _x_: *const std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  = & first_ ;
            operator_eq_57(LvalueRef::bind(_x_), LvalueRef::bind(&last_))
        }) {
            'for_body: {
                __invoke_33 ( LvalueRef ::bind ( & mut f_ ) , LvalueRef ::bind ( ((__invoke_27 ( LvalueRef ::bind ( & mut proj_ ) , LvalueRef ::bind ( & mut ( * ((std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator :: operator_deref ( LvalueRef::bind(&raw const first_ ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) , ) ;
            }
            std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator :: operator_inc_8 ( LvalueRef::bind(&raw mut first_ ) , ) ;
        }
        return std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ { in_ : first_ .clone() , fun : f_ .move_from() , } ;
    }
    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >,
        mut f_: FnPtr<fn(LvalueRef<Vec<libc::c_char>>)>,
        mut proj_: std_identity,
    ) -> std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__
    {
        let this = (this.as_ptr() as *const std_ranges___for_each_fn);
        let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ );
        return {
            temporary!(__tmp_32: std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ = ZeroInitialization::zero_init());
            std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ :: to_std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15___2_struct_std_ranges_dangling_class__lambda_at_ranges_algorithms_cpp_81_15_ ( RvalueRef::bind(&mut ( * (temporary!(__tmp_32 = ( { let _first_: std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( r_ ) , ) ; let _last_: std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  = std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( r_ ) , ) ; std_ranges___for_each_fn :: operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , _first_ , _last_ , f_ .move_from() , proj_ , ) } ) ) ) ) ) , )
        };
    }
}
pub static mut for_each_58: std::cell::LazyCell<std_ranges___for_each_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___for_each_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____
{
    pub in1: RandomAccessIterator<i32>,
    pub in2: RandomAccessIterator<i32>,
    pub out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___replace_fn {
    __empty: u8,
}
impl std_ranges___replace_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_int_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        old_value_: LvalueRef<Const<i32>>,
        new_value_: LvalueRef<Const<i32>>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___replace_fn);
        let old_value_ = (old_value_.as_ptr() as *const i32);
        let new_value_ = (new_value_.as_ptr() as *const i32);
        'loop_: while NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            'for_body: {
                if ((*((__invoke_16(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32))
                    == (*old_value_))
                {
                    (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                        as *mut i32)) = (*new_value_);
                }
            }
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_int_int_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        old_value_: LvalueRef<Const<i32>>,
        new_value_: LvalueRef<Const<i32>>,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___replace_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let old_value_ = (old_value_.as_ptr() as *const i32);
        let new_value_ = (new_value_.as_ptr() as *const i32);
        {
            temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_33,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_33,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_34,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_34,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___replace_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_int_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_33) , ParameterObject::bind(& mut __tmp_34) , LvalueRef ::bind ( old_value_ ) , LvalueRef ::bind ( new_value_ ) , proj_ , )
            })
        };
        return;
    }
}
pub static mut replace_59: std::cell::LazyCell<std_ranges___replace_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___replace_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___replace_if_fn {
    __empty: u8,
}
impl std_ranges___replace_if_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut pred_: FnPtr<fn(i32) -> bool>,
        new_value_: LvalueRef<Const<i32>>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___replace_if_fn);
        let new_value_ = (new_value_.as_ptr() as *const i32);
        'loop_: while NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            'for_body: {
                if __invoke_21(
                    LvalueRef::bind(&mut pred_),
                    LvalueRef::bind(
                        ((__invoke_16(
                            LvalueRef::bind(&mut proj_),
                            LvalueRef::bind(
                                &mut (*((Indirection::indirection((first_).bind_lvalue_const()))
                                    .as_ptr() as *mut i32)),
                            ),
                        ))
                        .as_ptr() as *mut i32),
                    ),
                ) {
                    (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                        as *mut i32)) = (*new_value_);
                }
            }
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        mut pred_: FnPtr<fn(i32) -> bool>,
        new_value_: LvalueRef<Const<i32>>,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___replace_if_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let new_value_ = (new_value_.as_ptr() as *const i32);
        {
            temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_35,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_35,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_36,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_36,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___replace_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_35) , ParameterObject::bind(& mut __tmp_36) , pred_ .move_from() , LvalueRef ::bind ( new_value_ ) , proj_ , )
            })
        };
        return;
    }
}
pub static mut replace_if_60: std::cell::LazyCell<std_ranges___replace_if_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___replace_if_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___generate_fn {
    __empty: u8,
}
impl std_ranges___generate_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class__lambda_at_ranges_algorithms_cpp_47_18_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut gen__: FnPtr<fn() -> i32>,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___generate_fn);
        'loop_: while NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            'for_body: {
                (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                    as *mut i32)) = __invoke_22(LvalueRef::bind(&mut gen__));
            }
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_class__lambda_at_ranges_algorithms_cpp_47_18_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        mut gen__: FnPtr<fn() -> i32>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___generate_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_37,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_37,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_38,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_38,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___generate_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class__lambda_at_ranges_algorithms_cpp_47_18_ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_37) , ParameterObject::bind(& mut __tmp_38) , gen__ .move_from() , )
            })
        };
        return;
    }
}
pub static mut generate_61: std::cell::LazyCell<std_ranges___generate_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___generate_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___reverse_fn {
    __empty: u8,
}
impl std_ranges___reverse_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___reverse_fn);
        object!(i_, (RandomAccessIterator<i32>), |i_| {
            temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_39,
                    Constructor::construct((&raw mut __tmp_39), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_40,
                    Constructor::construct((&raw mut __tmp_40), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , i_ , ParameterObject::bind(& mut __tmp_39) , ParameterObject::bind(& mut __tmp_40) , )
            })
        });
        object!(tail_, (RandomAccessIterator<i32>), |tail_| {
            Constructor::construct((tail_), ((&mut i_).bind_lvalue_const(),))
        });
        {
            if NotEqualComparable::is_not_equal(
                (first_).bind_lvalue_const(),
                (last_).bind_lvalue_const(),
            ) {
                PrefixDecrement::prefix_decrement((&mut tail_).bind_lvalue()).as_ptr();
                'loop_: while LessThanComparable::is_less(
                    (first_).bind_lvalue_const(),
                    (&mut tail_).bind_lvalue_const(),
                ) {
                    std_ranges___iswap__IterSwap :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iter_swap_1)) ) , LvalueRef ::bind ( first_ ) , LvalueRef ::bind ( & mut tail_ ) , ) ;
                    PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
                    PrefixDecrement::prefix_decrement((&mut tail_).bind_lvalue()).as_ptr();
                }
            }
            Constructor::construct((__return), ((&mut i_).bind_rvalue(),));
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut reverse_62: std::cell::LazyCell<std_ranges___reverse_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___reverse_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___push_heap_fn {
    __empty: u8,
}
impl std_ranges___push_heap_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___push_heap_fn);
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_41,
                    Constructor::construct((&raw mut __tmp_41), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_42,
                    Constructor::construct((&raw mut __tmp_42), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_41) , ParameterObject::bind(& mut __tmp_42) , )
            })
        });
        {
            temporary!(__tmp_43: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_43,
                    Constructor::construct((&raw mut __tmp_43), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_44,
                    Constructor::construct(
                        (&raw mut __tmp_44),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                push_heap_63(
                    ParameterObject::bind(&mut __tmp_43),
                    ParameterObject::bind(&mut __tmp_44),
                    __make_comp_proj_55(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
}
pub static mut push_heap_64: std::cell::LazyCell<std_ranges___push_heap_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___push_heap_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___pop_heap_fn {
    __empty: u8,
}
impl std_ranges___pop_heap_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___pop_heap_fn);
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_45: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_45,
                    Constructor::construct((&raw mut __tmp_45), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_46,
                    Constructor::construct((&raw mut __tmp_46), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_45) , ParameterObject::bind(& mut __tmp_46) , )
            })
        });
        {
            temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_47,
                    Constructor::construct((&raw mut __tmp_47), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_48,
                    Constructor::construct(
                        (&raw mut __tmp_48),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                pop_heap_65(
                    ParameterObject::bind(&mut __tmp_47),
                    ParameterObject::bind(&mut __tmp_48),
                    __make_comp_proj_55(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___pop_heap_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_49,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_49,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_50,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_50,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___pop_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_49) , ParameterObject::bind(& mut __tmp_50) , comp_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut pop_heap_66: std::cell::LazyCell<std_ranges___pop_heap_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___pop_heap_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___make_heap_fn {
    __empty: u8,
}
impl std_ranges___make_heap_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___make_heap_fn);
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_52: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_51,
                    Constructor::construct((&raw mut __tmp_51), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_52,
                    Constructor::construct((&raw mut __tmp_52), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_51) , ParameterObject::bind(& mut __tmp_52) , )
            })
        });
        {
            temporary!(__tmp_53: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_53,
                    Constructor::construct((&raw mut __tmp_53), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_54,
                    Constructor::construct(
                        (&raw mut __tmp_54),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                make_heap_67(
                    ParameterObject::bind(&mut __tmp_53),
                    ParameterObject::bind(&mut __tmp_54),
                    __make_comp_proj_55(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___make_heap_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_55,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_55,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_56,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_56,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___make_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_55) , ParameterObject::bind(& mut __tmp_56) , comp_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut make_heap_68: std::cell::LazyCell<std_ranges___make_heap_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___make_heap_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___sort_heap_fn {
    __empty: u8,
}
impl std_ranges___sort_heap_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___sort_heap_fn);
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_57,
                    Constructor::construct((&raw mut __tmp_57), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_58,
                    Constructor::construct((&raw mut __tmp_58), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_57) , ParameterObject::bind(& mut __tmp_58) , )
            })
        });
        {
            temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_59,
                    Constructor::construct((&raw mut __tmp_59), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_60,
                    Constructor::construct(
                        (&raw mut __tmp_60),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                sort_heap_69(
                    ParameterObject::bind(&mut __tmp_59),
                    ParameterObject::bind(&mut __tmp_60),
                    __make_comp_proj_55(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
}
pub static mut sort_heap_70: std::cell::LazyCell<std_ranges___sort_heap_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___sort_heap_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___sort_fn {
    __empty: u8,
}
impl std_ranges___sort_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        first_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        mut comp_: std_ranges_less,
        mut proj_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let this = (this.as_ptr() as *const std_ranges___sort_fn);
        object!(
            lasti_,
            (RandomAccessIterator<Vec<libc::c_char>>),
            |lasti_| {
                temporary!(__tmp_61: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_62: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_61,
                        Constructor::construct(
                            (&raw mut __tmp_61),
                            ((first_).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_62,
                        Constructor::construct((&raw mut __tmp_62), ((last_).bind_lvalue_const(),))
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_61) , ParameterObject::bind(& mut __tmp_62) , )
                })
            }
        );
        {
            temporary!(__tmp_63: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_64: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_63,
                    Constructor::construct((&raw mut __tmp_63), ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_64,
                    Constructor::construct(
                        (&raw mut __tmp_64),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                sort_71(
                    ParameterObject::bind(&mut __tmp_63),
                    ParameterObject::bind(&mut __tmp_64),
                    __make_comp_proj_56(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        first_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
        let this = (this.as_ptr() as *const std_ranges___sort_fn);
        object!(
            lasti_,
            (RandomAccessIterator<Vec<libc::c_char>>),
            |lasti_| {
                temporary!(__tmp_65: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_66: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_65,
                        Constructor::construct(
                            (&raw mut __tmp_65),
                            ((first_).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_66,
                        Constructor::construct((&raw mut __tmp_66), ((last_).bind_lvalue_const(),))
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_65) , ParameterObject::bind(& mut __tmp_66) , )
                })
            }
        );
        {
            temporary!(__tmp_67: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_68: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_67,
                    Constructor::construct((&raw mut __tmp_67), ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_68,
                    Constructor::construct(
                        (&raw mut __tmp_68),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                sort_72(
                    ParameterObject::bind(&mut __tmp_67),
                    ParameterObject::bind(&mut __tmp_68),
                    __make_comp_proj_55(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        r_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
        mut comp_: std_ranges_less,
        mut proj_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___sort_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        {
            temporary!(__tmp_69: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_70: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_69, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_69 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_70, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_70 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_69) , ParameterObject::bind(& mut __tmp_70) , comp_ , proj_ .move_from() , )
            })
        };
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        r_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___sort_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        {
            temporary!(__tmp_71: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_72: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_71, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_71 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_72, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_72 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_71) , ParameterObject::bind(& mut __tmp_72) , comp_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut sort_73: std::cell::LazyCell<std_ranges___sort_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___sort_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___partial_sort_fn {
    __empty: u8,
}
impl std_ranges___partial_sort_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        middle_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let middle_ = (middle_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___partial_sort_fn);
        if Cpp17EqualityComparable::is_equal(
            (first_).bind_lvalue_const(),
            (middle_).bind_lvalue_const(),
        ) {
            {
                temporary!(__tmp_73: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_74: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_73,
                        Constructor::construct(
                            (&raw mut __tmp_73),
                            ((first_).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_74,
                        Constructor::construct((&raw mut __tmp_74), ((last_).bind_lvalue_const(),))
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , __return , ParameterObject::bind(& mut __tmp_73) , ParameterObject::bind(& mut __tmp_74) , )
                })
            };
            return;
        }
        {
            temporary!(__tmp_75: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_76: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_75,
                        Constructor::construct(
                            (&raw mut __tmp_75),
                            ((first_).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_76,
                        Constructor::construct(
                            (&raw mut __tmp_76),
                            ((middle_).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___make_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut make_heap_68)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_75) , ParameterObject::bind(& mut __tmp_76) , comp_ , proj_ , )
                });
            }
        };
        object!(
            i_,
            (RandomAccessIterator<i32>),
            |i_| Constructor::construct((i_), ((middle_).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut i_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    let _args_1: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut i_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    let _args_2: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((first_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    __invoke_17(
                        LvalueRef::bind(&mut comp_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) {
                    {
                        temporary!(__tmp_77: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_78: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            ({
                                temporary!(
                                    __tmp_77,
                                    Constructor::construct(
                                        (&raw mut __tmp_77),
                                        ((first_).bind_lvalue_const(),)
                                    )
                                );
                                temporary!(
                                    __tmp_78,
                                    Constructor::construct(
                                        (&raw mut __tmp_78),
                                        ((middle_).bind_lvalue_const(),)
                                    )
                                );
                                std_ranges___pop_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut pop_heap_66)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_77) , ParameterObject::bind(& mut __tmp_78) , comp_ , proj_ , )
                            });
                        }
                    };
                    {
                        temporary!(__tmp_79: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        ({
                            temporary!(
                                __tmp_79,
                                Subtraction::subtraction(
                                    (&raw mut __tmp_79),
                                    (middle_).bind_lvalue_const(),
                                    (&(1_isize)).bind_lvalue_const()
                                )
                            );
                            std_ranges___iswap__IterSwap :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iter_swap_1)) ) , RvalueRef ::bind ( & mut __tmp_79 ) , LvalueRef ::bind ( & mut i_ ) , )
                        })
                    };
                    {
                        temporary!(__tmp_80: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_81: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        {
                            let mut __v: RandomAccessIterator<i32> =
                                ZeroInitialization::zero_init();
                            ({
                                temporary!(
                                    __tmp_80,
                                    Constructor::construct(
                                        (&raw mut __tmp_80),
                                        ((first_).bind_lvalue_const(),)
                                    )
                                );
                                temporary!(
                                    __tmp_81,
                                    Constructor::construct(
                                        (&raw mut __tmp_81),
                                        ((middle_).bind_lvalue_const(),)
                                    )
                                );
                                std_ranges___push_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut push_heap_64)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_80) , ParameterObject::bind(& mut __tmp_81) , comp_ , proj_ , )
                            });
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut i_).bind_lvalue()).as_ptr();
        }
        {
            temporary!(__tmp_82: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_83: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_82,
                        Constructor::construct(
                            (&raw mut __tmp_82),
                            ((first_).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_83,
                        Constructor::construct(
                            (&raw mut __tmp_83),
                            ((middle_).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___sort_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut sort_heap_70)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_82) , ParameterObject::bind(& mut __tmp_83) , comp_ , proj_ , )
                });
            }
        };
        Constructor::construct((__return), ((&mut i_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        middle_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let middle_ = (middle_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___partial_sort_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_84: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_86: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_84,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_84,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_85,
                    Constructor::construct((&raw mut __tmp_85), ((middle_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_86,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_86,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___partial_sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_84) , ParameterObject::bind(& mut __tmp_85) , ParameterObject::bind(& mut __tmp_86) , comp_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut partial_sort_74: std::cell::LazyCell<std_ranges___partial_sort_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___partial_sort_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___nth_element_fn {
    __empty: u8,
}
impl std_ranges___nth_element_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        nth_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let nth_ = (nth_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___nth_element_fn);
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_87: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_88: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_87,
                    Constructor::construct((&raw mut __tmp_87), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_88,
                    Constructor::construct((&raw mut __tmp_88), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_87) , ParameterObject::bind(& mut __tmp_88) , )
            })
        });
        {
            temporary!(__tmp_89: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_90: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_91: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_89,
                    Constructor::construct((&raw mut __tmp_89), ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_90,
                    Constructor::construct((&raw mut __tmp_90), ((nth_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_91,
                    Constructor::construct(
                        (&raw mut __tmp_91),
                        ((&mut lasti_).bind_lvalue_const(),)
                    )
                );
                nth_element_75(
                    ParameterObject::bind(&mut __tmp_89),
                    ParameterObject::bind(&mut __tmp_90),
                    ParameterObject::bind(&mut __tmp_91),
                    __make_comp_proj_55(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            })
        };
        Constructor::construct((__return), ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        nth_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let nth_ = (nth_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___nth_element_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_92: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_93: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_94: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_92,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_92,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_93,
                    Constructor::construct((&raw mut __tmp_93), ((nth_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_94,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_94,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___nth_element_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_92) , ParameterObject::bind(& mut __tmp_93) , ParameterObject::bind(& mut __tmp_94) , comp_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut nth_element_76: std::cell::LazyCell<std_ranges___nth_element_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___nth_element_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___lower_bound_fn {
    __empty: u8,
}
impl std_ranges___lower_bound_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        value_: LvalueRef<Const<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___lower_bound_fn);
        let value_ = (value_.as_ptr() as *const i32);
        let mut len_ : i64 = std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_13)) ) , LvalueRef ::bind ( first_ ) , LvalueRef ::bind ( last_ ) , ) ;
        'loop_: while ((len_) > (0_i64)) {
            let mut half_: i64 = ((len_) / (2_i64));
            object!(middle_, (RandomAccessIterator<i32>), |middle_| {
                Constructor::construct((middle_), ((first_).bind_lvalue_const(),))
            });
            std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_12)) ) , LvalueRef ::bind ( & mut middle_ ) , half_ , ) ;
            if __invoke_18(
                LvalueRef::bind(&mut comp_),
                LvalueRef::bind(
                    ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut middle_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32),
                ),
                LvalueRef::bind(value_),
            ) {
                CopyAssignable::copy_assign(
                    (first_).bind_lvalue(),
                    (&mut middle_).bind_lvalue_const(),
                )
                .as_ptr();
                PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
                len_ = (((len_) - (half_)) - (1_i64));
            } else {
                len_ = half_;
            }
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
}
pub static mut lower_bound_77: std::cell::LazyCell<std_ranges___lower_bound_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___lower_bound_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___upper_bound_fn {
    __empty: u8,
}
impl std_ranges___upper_bound_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        value_: LvalueRef<Const<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___upper_bound_fn);
        let value_ = (value_.as_ptr() as *const i32);
        let mut len_ : i64 = std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_13)) ) , LvalueRef ::bind ( first_ ) , LvalueRef ::bind ( last_ ) , ) ;
        'loop_: while ((len_) > (0_i64)) {
            let mut half_: i64 = ((len_) / (2_i64));
            object!(middle_, (RandomAccessIterator<i32>), |middle_| {
                Constructor::construct((middle_), ((first_).bind_lvalue_const(),))
            });
            std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_12)) ) , LvalueRef ::bind ( & mut middle_ ) , half_ , ) ;
            if __invoke_19(
                LvalueRef::bind(&mut comp_),
                LvalueRef::bind(value_),
                LvalueRef::bind(
                    ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut middle_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32),
                ),
            ) {
                len_ = half_;
            } else {
                CopyAssignable::copy_assign(
                    (first_).bind_lvalue(),
                    (&mut middle_).bind_lvalue_const(),
                )
                .as_ptr();
                PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
                len_ = (((len_) - (half_)) - (1_i64));
            }
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<CxxVector<i32>>,
        value_: LvalueRef<Const<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = (this.as_ptr() as *const std_ranges___upper_bound_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let value_ = (value_.as_ptr() as *const i32);
        {
            temporary!(__tmp_95: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_96: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_95,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_95,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_96,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_96,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___upper_bound_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const ( ( * this ) ) ) , __return , ParameterObject::bind(& mut __tmp_95) , ParameterObject::bind(& mut __tmp_96) , LvalueRef ::bind ( value_ ) , comp_ , proj_ , )
            })
        };
        return;
    }
}
pub static mut upper_bound_78: std::cell::LazyCell<std_ranges___upper_bound_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___upper_bound_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___equal_range_fn {
    __empty: u8,
}
impl std_ranges___equal_range_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , value_: LvalueRef<Const<i32 >>, mut comp_ : std_ranges_less , mut proj_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___equal_range_fn);
        let value_ = (value_.as_ptr() as *const i32);
        let mut len_ : i64 = std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_13)) ) , LvalueRef ::bind ( first_ ) , LvalueRef ::bind ( last_ ) , ) ;
        'loop_: while ((len_) > (0_i64)) {
            let mut half_: i64 = ((len_) / (2_i64));
            object!(middle_, (RandomAccessIterator<i32>), |middle_| {
                Constructor::construct((middle_), ((first_).bind_lvalue_const(),))
            });
            std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_12)) ) , LvalueRef ::bind ( & mut middle_ ) , half_ , ) ;
            if __invoke_18(
                LvalueRef::bind(&mut comp_),
                LvalueRef::bind(
                    ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut middle_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32),
                ),
                LvalueRef::bind(value_),
            ) {
                CopyAssignable::copy_assign(
                    (first_).bind_lvalue(),
                    (&mut middle_).bind_lvalue_const(),
                )
                .as_ptr();
                PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
                len_ = (((len_) - (half_)) - (1_i64));
            } else if __invoke_19(
                LvalueRef::bind(&mut comp_),
                LvalueRef::bind(value_),
                LvalueRef::bind(
                    ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut middle_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32),
                ),
            ) {
                len_ = half_;
            } else {
                object!(left_, (RandomAccessIterator<i32>), |left_| {
                    temporary!(__tmp_97: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_98: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_97,
                            Constructor::construct(
                                (&raw mut __tmp_97),
                                ((first_).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_98,
                            Constructor::construct(
                                (&raw mut __tmp_98),
                                ((&mut middle_).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___lower_bound_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut lower_bound_77)) ) , left_ , ParameterObject::bind(& mut __tmp_97) , ParameterObject::bind(& mut __tmp_98) , LvalueRef ::bind ( value_ ) , comp_ , proj_ , )
                    })
                });
                std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_12)) ) , LvalueRef ::bind ( first_ ) , len_ , ) ;
                object!(right_, (RandomAccessIterator<i32>), |right_| {
                    temporary!(__tmp_99: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_100: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_99,
                            Constructor::construct(
                                (&raw mut __tmp_99),
                                (
                                    (PrefixIncrement::prefix_increment(
                                        (&mut middle_).bind_lvalue()
                                    )
                                    .as_ptr())
                                    .bind_lvalue_const(),
                                )
                            )
                        );
                        temporary!(
                            __tmp_100,
                            Constructor::construct(
                                (&raw mut __tmp_100),
                                ((first_).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___upper_bound_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut upper_bound_78)) ) , right_ , ParameterObject::bind(& mut __tmp_99) , ParameterObject::bind(& mut __tmp_100) , LvalueRef ::bind ( value_ ) , comp_ , proj_ , )
                    })
                });
                {
                    temporary!(__tmp_101: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_102: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    return {
                        let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_101, Constructor::construct((&raw mut __tmp_101), ((& mut left_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_102, Constructor::construct((&raw mut __tmp_102), ((& mut right_ ).bind_lvalue_const(),)) )) ) ;
                        __v
                    };
                };
            }
        }
        {
            temporary!(__tmp_103: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_104: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_103, Constructor::construct((&raw mut __tmp_103), ((first_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_104, Constructor::construct((&raw mut __tmp_104), ((first_ ).bind_lvalue_const(),)) )) ) ;
                __v
            };
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, value_: LvalueRef<Const<i32 >>, mut comp_ : std_ranges_less , mut proj_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = (this.as_ptr() as *const std_ranges___equal_range_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let value_ = (value_.as_ptr() as *const i32);
        {
            temporary!(__tmp_105: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_106: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_105,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_105,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_106,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_106,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___equal_range_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_105) , ParameterObject::bind(& mut __tmp_106) , LvalueRef ::bind ( value_ ) , comp_ , proj_ , )
            });
        };
    }
}
pub static mut equal_range_79: std::cell::LazyCell<std_ranges___equal_range_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___equal_range_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___merge_fn {
    __empty: u8,
}
impl std_ranges___merge_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___merge_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) {
            if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first2_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            } else {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut result_),
            );
        }
        let mut copy1_ : std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ = { temporary!(__tmp_107: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_108: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_107, Constructor::construct((&raw mut __tmp_107), ((first1_ ).bind_rvalue(),)) ); temporary!(__tmp_108, Constructor::construct((&raw mut __tmp_108), ((last1_ ).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_47)) ) , ParameterObject::bind(& mut __tmp_107) , ParameterObject::bind(& mut __tmp_108) , result_ , ) } ) } ;
        let mut copy2_ : std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ = { temporary!(__tmp_109: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_110: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_109, Constructor::construct((&raw mut __tmp_109), ((first2_ ).bind_rvalue(),)) ); temporary!(__tmp_110, Constructor::construct((&raw mut __tmp_110), ((last2_ ).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_47)) ) , ParameterObject::bind(& mut __tmp_109) , ParameterObject::bind(& mut __tmp_110) , copy1_ . out , ) } ) } ;
        return {
            let mut __v: std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            {
                Constructor::construct(
                    (&raw mut (*&raw mut __v).in1),
                    ((&mut copy1_.in_).bind_rvalue(),),
                );
                Constructor::construct(
                    (&raw mut (*&raw mut __v).in2),
                    ((&mut copy2_.in_).bind_rvalue(),),
                );
                (&raw mut (*&raw mut __v).out).write(copy2_.out);
            };
            __v
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = (this.as_ptr() as *const std_ranges___merge_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_111: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_112: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_113: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_114: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_111,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_111,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_112,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_112,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_113,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_113,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_114,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_114,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___merge_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_111) , ParameterObject::bind(& mut __tmp_112) , ParameterObject::bind(& mut __tmp_113) , ParameterObject::bind(& mut __tmp_114) , result_ , comp_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut merge_80: std::cell::LazyCell<std_ranges___merge_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___merge_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___includes_fn {
    __empty: u8,
}
impl std_ranges___includes_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        first1_: ParameterObject<RandomAccessIterator<i32>>,
        last1_: ParameterObject<RandomAccessIterator<i32>>,
        first2_: ParameterObject<RandomAccessIterator<i32>>,
        last2_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___includes_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) {
            if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                return false;
            } else if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            } else {
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            }
        }
        return Cpp17EqualityComparable::is_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        );
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r1_: LvalueRef<CxxVector<i32>>,
        r2_: RvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges___includes_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_115: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_116: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_117: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_118: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_115,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_115,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_116,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_116,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_117,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_117,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_118,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_118,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___includes_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_115) , ParameterObject::bind(& mut __tmp_116) , ParameterObject::bind(& mut __tmp_117) , ParameterObject::bind(& mut __tmp_118) , comp_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut includes_81: std::cell::LazyCell<std_ranges___includes_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___includes_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___set_union_fn {
    __empty: u8,
}
impl std_ranges___set_union_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___set_union_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) {
            if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            } else if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first2_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            } else {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut result_),
            );
        }
        let mut copy1_ : std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ = { temporary!(__tmp_119: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_120: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_119, Constructor::construct((&raw mut __tmp_119), ((first1_ ).bind_rvalue(),)) ); temporary!(__tmp_120, Constructor::construct((&raw mut __tmp_120), ((last1_ ).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_47)) ) , ParameterObject::bind(& mut __tmp_119) , ParameterObject::bind(& mut __tmp_120) , result_ , ) } ) } ;
        let mut copy2_ : std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ = { temporary!(__tmp_121: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_122: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_121, Constructor::construct((&raw mut __tmp_121), ((first2_ ).bind_rvalue(),)) ); temporary!(__tmp_122, Constructor::construct((&raw mut __tmp_122), ((last2_ ).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_47)) ) , ParameterObject::bind(& mut __tmp_121) , ParameterObject::bind(& mut __tmp_122) , copy1_ . out , ) } ) } ;
        return {
            let mut __v: std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            {
                Constructor::construct(
                    (&raw mut (*&raw mut __v).in1),
                    ((&mut copy1_.in_).bind_rvalue(),),
                );
                Constructor::construct(
                    (&raw mut (*&raw mut __v).in2),
                    ((&mut copy2_.in_).bind_rvalue(),),
                );
                (&raw mut (*&raw mut __v).out).write(copy2_.out);
            };
            __v
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = (this.as_ptr() as *const std_ranges___set_union_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_123: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_124: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_125: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_126: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_123,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_123,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_124,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_124,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_125,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_125,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_126,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_126,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___set_union_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_123) , ParameterObject::bind(& mut __tmp_124) , ParameterObject::bind(& mut __tmp_125) , ParameterObject::bind(& mut __tmp_126) , result_ , comp_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut set_union_82: std::cell::LazyCell<std_ranges___set_union_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___set_union_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___set_intersection_fn {
    __empty: u8,
}
impl std_ranges___set_intersection_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___set_intersection_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) {
            if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            } else if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            } else {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut result_),
                );
            }
        }
        object!(last1i_, (RandomAccessIterator<i32>), |last1i_| {
            temporary!(__tmp_127: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_128: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_127,
                    Constructor::construct((&raw mut __tmp_127), ((first1_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_128,
                    Constructor::construct((&raw mut __tmp_128), ((last1_).bind_rvalue(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , last1i_ , ParameterObject::bind(& mut __tmp_127) , ParameterObject::bind(& mut __tmp_128) , )
            })
        });
        object!(last2i_, (RandomAccessIterator<i32>), |last2i_| {
            temporary!(__tmp_129: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_130: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_129,
                    Constructor::construct((&raw mut __tmp_129), ((first2_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_130,
                    Constructor::construct((&raw mut __tmp_130), ((last2_).bind_rvalue(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , last2i_ , ParameterObject::bind(& mut __tmp_129) , ParameterObject::bind(& mut __tmp_130) , )
            })
        });
        return {
            let mut __v: std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            {
                Constructor::construct(
                    (&raw mut (*&raw mut __v).in1),
                    ((&mut last1i_).bind_rvalue(),),
                );
                Constructor::construct(
                    (&raw mut (*&raw mut __v).in2),
                    ((&mut last2i_).bind_rvalue(),),
                );
                (&raw mut (*&raw mut __v).out).write(result_);
            };
            __v
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = (this.as_ptr() as *const std_ranges___set_intersection_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_131: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_132: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_133: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_134: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_131,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_131,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_132,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_132,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_133,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_133,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_134,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_134,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___set_intersection_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_131) , ParameterObject::bind(& mut __tmp_132) , ParameterObject::bind(& mut __tmp_133) , ParameterObject::bind(& mut __tmp_134) , result_ , comp_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut set_intersection_83: std::cell::LazyCell<std_ranges___set_intersection_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___set_intersection_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___set_difference_fn {
    __empty: u8,
}
impl std_ranges___set_difference_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___set_difference_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            (first2_).bind_lvalue_const(),
            (last2_).bind_lvalue_const(),
        )) {
            if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut result_),
                );
            } else if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj2_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first2_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj1_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first1_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            } else {
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr();
            }
        }
        {
            temporary!(__tmp_135: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_136: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_135,
                    Constructor::construct((&raw mut __tmp_135), ((first1_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_136,
                    Constructor::construct((&raw mut __tmp_136), ((last1_).bind_rvalue(),))
                );
                std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_47)) ) , ParameterObject::bind(& mut __tmp_135) , ParameterObject::bind(& mut __tmp_136) , result_ , )
            });
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = (this.as_ptr() as *const std_ranges___set_difference_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_137: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_138: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_139: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_140: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_137,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_137,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_138,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_138,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_139,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_139,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_140,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_140,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___set_difference_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_137) , ParameterObject::bind(& mut __tmp_138) , ParameterObject::bind(& mut __tmp_139) , ParameterObject::bind(& mut __tmp_140) , result_ , comp_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut set_difference_84: std::cell::LazyCell<std_ranges___set_difference_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___set_difference_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___clamp_fn {
    __empty: u8,
}
impl std_ranges___clamp_fn {
    pub unsafe fn operator_call_1_int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        val_: LvalueRef<Const<i32>>,
        lo_: LvalueRef<Const<i32>>,
        hi_: LvalueRef<Const<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_ranges___clamp_fn);
        let val_ = (val_.as_ptr() as *const i32);
        let lo_ = (lo_.as_ptr() as *const i32);
        let hi_ = (hi_.as_ptr() as *const i32);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        let proj_val_: *const i32 =
            ((__invoke_23(LvalueRef::bind(&mut proj_), LvalueRef::bind(val_))).as_ptr()
                as *const i32);
        if __invoke_24(
            LvalueRef::bind(&mut comp_),
            LvalueRef::bind(proj_val_),
            LvalueRef::bind(
                ((__invoke_23(LvalueRef::bind(&mut proj_), LvalueRef::bind(lo_))).as_ptr()
                    as *const i32),
            ),
        ) {
            return LvalueRef::bind(lo_);
        } else if __invoke_24(
            LvalueRef::bind(&mut comp_),
            LvalueRef::bind(
                ((__invoke_23(LvalueRef::bind(&mut proj_), LvalueRef::bind(hi_))).as_ptr()
                    as *const i32),
            ),
            LvalueRef::bind(proj_val_),
        ) {
            return LvalueRef::bind(hi_);
        } else {
            return LvalueRef::bind(val_);
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut clamp_85: std::cell::LazyCell<std_ranges___clamp_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___clamp_fn>::default() });
static mut __ptr_to_nonvolatile_86: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (!(false)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___lexicographical_compare_fn {
    __empty: u8,
}
impl std_ranges___lexicographical_compare_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        first1_: ParameterObject<RandomAccessIterator<i32>>,
        last1_: ParameterObject<RandomAccessIterator<i32>>,
        first2_: ParameterObject<RandomAccessIterator<i32>>,
        last2_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let first1_ = (first1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last1_ = (last1_.as_ptr() as *mut RandomAccessIterator<i32>);
        let first2_ = (first2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last2_ = (last2_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___lexicographical_compare_fn);
        {
            {
                let sized_iters_: bool = ((true) && (true));
                {
                    let use_memcmp_: bool =
                        ((false) && (false) && (false) && ((true) || (false)) && (true) && (true));
                    {}
                }
                'loop_: while (NotEqualComparable::is_not_equal(
                    (first1_).bind_lvalue_const(),
                    (last1_).bind_lvalue_const(),
                )) && (NotEqualComparable::is_not_equal(
                    (first2_).bind_lvalue_const(),
                    (last2_).bind_lvalue_const(),
                )) {
                    'for_body: {
                        if ({
                            let _args_1: *mut i32 = ((__invoke_16(
                                LvalueRef::bind(&mut proj1_),
                                LvalueRef::bind(
                                    &mut (*((Indirection::indirection(
                                        (first1_).bind_lvalue_const(),
                                    ))
                                    .as_ptr()
                                        as *mut i32)),
                                ),
                            ))
                            .as_ptr()
                                as *mut i32);
                            let _args_2: *mut i32 = ((__invoke_16(
                                LvalueRef::bind(&mut proj2_),
                                LvalueRef::bind(
                                    &mut (*((Indirection::indirection(
                                        (first2_).bind_lvalue_const(),
                                    ))
                                    .as_ptr()
                                        as *mut i32)),
                                ),
                            ))
                            .as_ptr()
                                as *mut i32);
                            __invoke_17(
                                LvalueRef::bind(&mut comp_),
                                LvalueRef::bind(_args_1),
                                LvalueRef::bind(_args_2),
                            )
                        }) {
                            return true;
                        }
                        if ({
                            let _args_1: *mut i32 = ((__invoke_16(
                                LvalueRef::bind(&mut proj2_),
                                LvalueRef::bind(
                                    &mut (*((Indirection::indirection(
                                        (first2_).bind_lvalue_const(),
                                    ))
                                    .as_ptr()
                                        as *mut i32)),
                                ),
                            ))
                            .as_ptr()
                                as *mut i32);
                            let _args_2: *mut i32 = ((__invoke_16(
                                LvalueRef::bind(&mut proj1_),
                                LvalueRef::bind(
                                    &mut (*((Indirection::indirection(
                                        (first1_).bind_lvalue_const(),
                                    ))
                                    .as_ptr()
                                        as *mut i32)),
                                ),
                            ))
                            .as_ptr()
                                as *mut i32);
                            __invoke_17(
                                LvalueRef::bind(&mut comp_),
                                LvalueRef::bind(_args_1),
                                LvalueRef::bind(_args_2),
                            )
                        }) {
                            return false;
                        }
                    }
                    {
                        PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                        &(PrefixIncrement::prefix_increment((first2_).bind_lvalue()).as_ptr())
                    };
                }
                return (Cpp17EqualityComparable::is_equal(
                    (first1_).bind_lvalue_const(),
                    (last1_).bind_lvalue_const(),
                )) && (NotEqualComparable::is_not_equal(
                    (first2_).bind_lvalue_const(),
                    (last2_).bind_lvalue_const(),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r1_: LvalueRef<CxxVector<i32>>,
        r2_: LvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges___lexicographical_compare_fn);
        let r1_ = (r1_.as_ptr() as *mut CxxVector<i32>);
        let r2_ = (r2_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_141: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_142: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_143: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_144: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_141,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_141,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_142,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_142,
                        LvalueRef::bind(r1_),
                    )
                );
                temporary!(
                    __tmp_143,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_143,
                        LvalueRef::bind(r2_),
                    )
                );
                temporary!(
                    __tmp_144,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_144,
                        LvalueRef::bind(r2_),
                    )
                );
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___lexicographical_compare_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_141) , ParameterObject::bind(& mut __tmp_142) , ParameterObject::bind(& mut __tmp_143) , ParameterObject::bind(& mut __tmp_144) , comp_ , _proj1_ , _proj2_ , )
            });
        };
    }
}
pub static mut lexicographical_compare_87: std::cell::LazyCell<
    std_ranges___lexicographical_compare_fn,
> = std::cell::LazyCell::new(|| unsafe { <std_ranges___lexicographical_compare_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub in_: RandomAccessIterator<i32>,
    pub found: bool,
}
impl std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).in_).write(RandomAccessIterator::default() ); (&raw mut (*this).found).write(false ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___next_permutation_fn {
    __empty: u8,
}
impl std_ranges___next_permutation_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut comp_ : std_ranges_less , mut proj_ : std_identity , ) -> std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___next_permutation_fn);
        if Cpp17EqualityComparable::is_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            return {
                let mut __v: std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                {
                    Constructor::construct(
                        (&raw mut (*&raw mut __v).in_),
                        ((first_).bind_rvalue(),),
                    );
                    (&raw mut (*&raw mut __v).found).write(false);
                };
                __v
            };
        }
        object!(
            i_,
            (RandomAccessIterator<i32>),
            |i_| Constructor::construct((i_), ((first_).bind_lvalue_const(),))
        );
        PrefixIncrement::prefix_increment((&mut i_).bind_lvalue()).as_ptr();
        if Cpp17EqualityComparable::is_equal(
            (&mut i_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            return {
                let mut __v: std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                {
                    Constructor::construct(
                        (&raw mut (*&raw mut __v).in_),
                        ((&mut i_).bind_rvalue(),),
                    );
                    (&raw mut (*&raw mut __v).found).write(false);
                };
                __v
            };
        }
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_145: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_146: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_145,
                    Constructor::construct((&raw mut __tmp_145), ((first_).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_146,
                    Constructor::construct((&raw mut __tmp_146), ((last_).bind_lvalue_const(),))
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_14)) ) , lasti_ , ParameterObject::bind(& mut __tmp_145) , ParameterObject::bind(& mut __tmp_146) , )
            })
        });
        CopyAssignable::copy_assign((&mut i_).bind_lvalue(), (&mut lasti_).bind_lvalue_const())
            .as_ptr();
        PrefixDecrement::prefix_decrement((&mut i_).bind_lvalue()).as_ptr();
        'loop_: while true {
            object!(ii_, (RandomAccessIterator<i32>), |ii_| {
                Constructor::construct((ii_), ((&mut i_).bind_lvalue_const(),))
            });
            PrefixDecrement::prefix_decrement((&mut i_).bind_lvalue()).as_ptr();
            if ({
                let _args_1: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((&mut i_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                let _args_2: *mut i32 = ((__invoke_16(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((&mut ii_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32);
                __invoke_17(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                object!(
                    j_,
                    (RandomAccessIterator<i32>),
                    |j_| Constructor::construct((j_), ((&mut lasti_).bind_lvalue_const(),))
                );
                'loop_: while !(({
                    let _args_1: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut i_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    let _args_2: *mut i32 = ((__invoke_16(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection(
                                (PrefixDecrement::prefix_decrement((&mut j_).bind_lvalue())
                                    .as_ptr())
                                .bind_lvalue_const(),
                            ))
                            .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    __invoke_17(
                        LvalueRef::bind(&mut comp_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) as bool)
                {}
                std_ranges___iswap__IterSwap :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iter_swap_1)) ) , LvalueRef ::bind ( & mut i_ ) , LvalueRef ::bind ( & mut j_ ) , ) ;
                {
                    temporary!(__tmp_147: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_148: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        ({
                            temporary!(
                                __tmp_147,
                                Constructor::construct(
                                    (&raw mut __tmp_147),
                                    ((&mut ii_).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_148,
                                Constructor::construct(
                                    (&raw mut __tmp_148),
                                    ((last_).bind_lvalue_const(),)
                                )
                            );
                            std_ranges___reverse_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_62)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_147) , ParameterObject::bind(& mut __tmp_148) , )
                        });
                    }
                };
                return {
                    let mut __v: std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                    {
                        Constructor::construct(
                            (&raw mut (*&raw mut __v).in_),
                            ((&mut lasti_).bind_rvalue(),),
                        );
                        (&raw mut (*&raw mut __v).found).write(true);
                    };
                    __v
                };
            }
            if Cpp17EqualityComparable::is_equal(
                (&mut i_).bind_lvalue_const(),
                (first_).bind_lvalue_const(),
            ) {
                {
                    temporary!(__tmp_149: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_150: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        ({
                            temporary!(
                                __tmp_149,
                                Constructor::construct(
                                    (&raw mut __tmp_149),
                                    ((first_).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_150,
                                Constructor::construct(
                                    (&raw mut __tmp_150),
                                    ((last_).bind_lvalue_const(),)
                                )
                            );
                            std_ranges___reverse_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_62)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_149) , ParameterObject::bind(& mut __tmp_150) , )
                        });
                    }
                };
                return {
                    let mut __v: std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                    {
                        Constructor::construct(
                            (&raw mut (*&raw mut __v).in_),
                            ((&mut lasti_).bind_rvalue(),),
                        );
                        (&raw mut (*&raw mut __v).found).write(false);
                    };
                    __v
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, mut comp_ : std_ranges_less , mut proj_ : std_identity , ) -> std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = (this.as_ptr() as *const std_ranges___next_permutation_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_151: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_152: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_151,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_151,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_152,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))
                        ),
                        &raw mut __tmp_152,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___next_permutation_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_151) , ParameterObject::bind(& mut __tmp_152) , comp_ , proj_ , )
            });
        };
    }
}
pub static mut next_permutation_88: std::cell::LazyCell<std_ranges___next_permutation_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___next_permutation_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ {
    _M_value: FnPtr<Generic>,
}
impl std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(lambda!(Generic, {}, |x: LvalueRef<
            Vec<libc::c_char>,
        >|
         -> bool {
            let x = (x.as_ptr() as *mut Vec<libc::c_char>);
            return (((*x).len() - 1) > (3_usize));
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<Generic>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<Generic>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__);
        return true;
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<Generic>> {
        let this = (this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ {
    _M_value: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>,
}
impl std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(
            FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>::new(
                |s: LvalueRef<Const<Vec<libc::c_char>>>| -> usize {
                    unsafe {
                        let s = (s.as_ptr() as *const Vec<libc::c_char>);
                        return ((*s).len() - 1);
                    }
                },
            ),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        t_: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>,
    ) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>> {
        let this = (this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>>> {
        let this = (this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_char_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_iota_view_char__char___Sentinel {
    _M_bound: libc::c_char,
}
impl std_ranges_iota_view_char__char___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_char__char___Sentinel {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_char__char___Sentinel {
                _M_bound: (0 as libc::c_char),
            }
        }
    }
}
pub unsafe fn operator_eq_89(
    x_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_iota_view_char__char___Iterator);
    let y_ = (y_.as_ptr() as *const std_ranges_iota_view_char__char___Iterator);
    return (((*x_)._M_value as i32) == ((*y_)._M_value as i32));
}
pub unsafe fn operator_cmp_90(
    x_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_iota_view_char__char___Iterator);
    let y_ = (y_.as_ptr() as *const std_ranges_iota_view_char__char___Iterator);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value as i32),
        &((*y_)._M_value as i32),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_iota_view_char__char___Iterator {
    pub __base: std_ranges___detail___iota_view_iter_cat_char_,
    _M_value: libc::c_char,
}
impl Upcast<std_ranges___detail___iota_view_iter_cat_char_>
    for std_ranges_iota_view_char__char___Iterator
{
    unsafe fn upcast(
        __p: *mut std_ranges_iota_view_char__char___Iterator,
    ) -> *mut std_ranges___detail___iota_view_iter_cat_char_ {
        (base_ptr!(__p, __base) as *mut std_ranges___detail___iota_view_iter_cat_char_)
    }
}
impl Downcast<std_ranges_iota_view_char__char___Iterator>
    for std_ranges___detail___iota_view_iter_cat_char_
{
    unsafe fn downcast(
        __p: *mut std_ranges___detail___iota_view_iter_cat_char_,
    ) -> *mut std_ranges_iota_view_char__char___Iterator {
        (derived_ptr!(__p, std_ranges_iota_view_char__char___Iterator, __base)
            as *mut std_ranges_iota_view_char__char___Iterator)
    }
}
impl std_ranges_iota_view_char__char___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: libc::c_char) {
        (&raw mut (*this).__base)
            .write(<std_ranges___detail___iota_view_iter_cat_char_>::default());
        (&raw mut (*this)._M_value).write(value_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = (this.as_ptr() as *const std_ranges_iota_view_char__char___Iterator);
        return (*this)._M_value;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_char__char___Iterator> {
        let this = (this.as_ptr() as *mut std_ranges_iota_view_char__char___Iterator);
        (*this)._M_value.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_iota_view_char__char___Iterator {
    type DifferenceType = i32;
    type ValueType = libc::c_char;
    type Pointer = ();
    type Reference = libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_iota_view_char__char___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_char__char___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_char_>::default(),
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
pub struct std_ranges_iota_view_char__char_ {
    pub __base: std_ranges_view_interface_std_ranges_iota_view_char__char__,
    _M_value: libc::c_char,
    _M_bound: libc::c_char,
}
impl Upcast<std_ranges_view_interface_std_ranges_iota_view_char__char__>
    for std_ranges_iota_view_char__char_
{
    unsafe fn upcast(
        __p: *mut std_ranges_iota_view_char__char_,
    ) -> *mut std_ranges_view_interface_std_ranges_iota_view_char__char__ {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_iota_view_char__char__)
    }
}
impl Downcast<std_ranges_iota_view_char__char_>
    for std_ranges_view_interface_std_ranges_iota_view_char__char__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_iota_view_char__char__,
    ) -> *mut std_ranges_iota_view_char__char_ {
        (derived_ptr!(__p, std_ranges_iota_view_char__char_, __base)
            as *mut std_ranges_iota_view_char__char_)
    }
}
impl std_ranges_iota_view_char__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut value_: libc::c_char,
        mut bound_: libc::c_char,
    ) {
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_ranges_iota_view_char__char__>::default());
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
    ) -> std_ranges_iota_view_char__char___Iterator {
        let this = (this.as_ptr() as *const std_ranges_iota_view_char__char_);
        return {
            let mut __v: std_ranges_iota_view_char__char___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_char__char___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_value,
            );
            __v
        };
    }
    pub unsafe fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_char__char___Iterator {
        let this = (this.as_ptr() as *const std_ranges_iota_view_char__char_);
        return {
            let mut __v: std_ranges_iota_view_char__char___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_iota_view_char__char___Iterator::constructor_2(
                &raw mut __v,
                (*this)._M_bound,
            );
            __v
        };
    }
}
impl Default for std_ranges_iota_view_char__char_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_char__char_ {
                __base: <std_ranges_view_interface_std_ranges_iota_view_char__char__>::default(),
                _M_value: (0 as libc::c_char),
                _M_bound: (0 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Iota {
    __empty: u8,
}
impl std_ranges_views__Iota {
    pub unsafe fn operator_call_2_char_char(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<libc::c_char>,
        f_: RvalueRef<libc::c_char>,
    ) -> std_ranges_iota_view_char__char_ {
        let this = (this.as_ptr() as *const std_ranges_views__Iota);
        let e_ = (e_.as_ptr() as *mut libc::c_char);
        let f_ = (f_.as_ptr() as *mut libc::c_char);
        return {
            let mut __v: std_ranges_iota_view_char__char_ = ZeroInitialization::zero_init();
            std_ranges_iota_view_char__char_::constructor_3(&raw mut __v, (*e_), (*f_));
            __v
        };
    }
}
pub static mut iota_91: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<Generic> >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<Generic> ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ , pub _M_arg : FnPtr<Generic> , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ , r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ ); let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); { temporary!(__tmp_153: std_ranges_views__Filter = ZeroInitialization::zero_init());std_ranges_views__Filter :: operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_80_30__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_153 = <std_ranges_views__Filter >::default() ) ) ) ) , __return , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ , pub _M_arg : FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ ); let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); return { temporary!(__tmp_154: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_84_32__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_154 = <std_ranges_views__Transform >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___
{
    __empty: u8,
}
pub unsafe fn operator_bitor_94(
    __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__,
    r_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ >,
) {
    let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ );
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}pub unsafe fn operator_bitor_95 ( r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__{
    let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ );
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_algorithms_cpp_80_30_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<Generic> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_);
        let args_ = (args_.as_ptr() as *mut FnPtr<Generic>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_algorithms_cpp_84_32_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_);
        let args_ =
            (args_.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let t_ = (t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); (&raw mut (*this)._M_r).write((t_ ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , _M_r : *mut CxxVector<Vec<libc::c_char>> , }
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______> for std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn upcast(__p: *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) } }
impl Downcast<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) -> *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  { (derived_ptr!(__p, std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base) as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) } }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn begin ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this = (this.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , __return , LvalueRef ::bind ( & mut ( * ( * this ) . _M_r ) ) , ) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this = (this.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , __return , LvalueRef ::bind ( & mut ( * ( * this ) . _M_r ) ) , ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let other_ = (other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); (&raw mut (*this)._M_offset).write(( - 1_i32 as i64 ) ); assign!(( * this )  = RvalueRef(( * other_ ) )) ;
} pub unsafe fn _M_has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); return ( ( ( * this ) . _M_offset ) >= ( 0_i64 ) ) ;
} pub unsafe fn _M_get ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , r_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); let r_ = (r_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } { temporary!(__tmp_155: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());Addition::addition((__return), (temporary!(__tmp_155, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_155 , LvalueRef ::bind ( r_ ) , ) )).bind_lvalue_const(), (&(( ( * this ) . _M_offset as isize ) )).bind_lvalue_const()) } ;
return ;
;
} pub unsafe fn _M_set ( this: LvalueRef<Self> , r_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, it_: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>> >>, ) { let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); let r_ = (r_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let it_ = (it_.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>> ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } { temporary!(__tmp_157: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( * this ) . _M_offset = ( ( match ((temporary!(__tmp_157, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_157 , LvalueRef ::bind ( r_ ) , ) ) as *const RandomAccessIterator<Vec<libc::c_char>> ),) { (tmp_156_,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (it_ ).bind_lvalue_const(), (tmp_156_ ).bind_lvalue_const()); __r} } } ) as i64 ) } ;
} }
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); let other_ = (other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); ( * this ) . _M_offset = ( * other_ ) . _M_offset ;
( * other_ ) . _M_offset = ( - 1_i32 as i64 ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    __empty: u8,
}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
{ return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn operator_eq_57(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator );
    let y_ = (y_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator );
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , _M_current : RandomAccessIterator<Vec<libc::c_char>> , _M_parent : *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______> for std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator ) -> *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  { (base_ptr!(__p, __base) as *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { unsafe fn downcast(__p: *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ) -> *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator ) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ , current_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator > { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator ); { temporary!(__tmp_159: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_160: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_158: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut ( * this ) . _M_current ).bind_lvalue(), (temporary!(__tmp_158, ( { temporary!(__tmp_159, Constructor::construct((&raw mut __tmp_159), ((PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ).bind_rvalue(),)) ); temporary!(__tmp_160, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_160 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); let _pred_: *mut FnPtr<Generic>  = ref_96 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<Generic> ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_algorithms_cpp_80_30__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_51)) ) , &raw mut __tmp_158 , ParameterObject::bind(& mut __tmp_159) , ParameterObject::bind(& mut __tmp_160) , _pred_ , <std_identity >::default() , ) } ) )).bind_rvalue()).as_ptr() } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = RandomAccessIterator<Vec<libc::c_char>> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ { pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ , pub _M_base : std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , _M_pred : std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___> for std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ ) -> *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ ) -> *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ ) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , mut pred_: FnPtr<Generic> , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__::constructor_3(&raw mut (*this)._M_pred, RvalueRef::bind(& mut pred_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ ); if std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: _M_has_value ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) { { temporary!(__tmp_161: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_161, ( { let _r_: *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: _M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , &raw mut __tmp_161 , LvalueRef ::bind ( _r_ ) , ) } ) )) ) ;
__v } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_, (RandomAccessIterator<Vec<libc::c_char>> ), |it_| { temporary!(__tmp_162: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_163: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( { temporary!(__tmp_162, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_162 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); temporary!(__tmp_163, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_163 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); let _pred_: *mut FnPtr<Generic>  = ref_96 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<Generic> ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_algorithms_cpp_80_30__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_51)) ) , it_ , ParameterObject::bind(& mut __tmp_162) , ParameterObject::bind(& mut __tmp_163) , _pred_ , <std_identity >::default() , ) } )  }); ;
;
( { let _r_: *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: _M_set ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & it_ ) , ) } ) ;
{ temporary!(__tmp_164: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_164, Constructor::construct((&raw mut __tmp_164), ((& mut it_ ).bind_rvalue(),)) )) ) ;
__v } } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ ); { { temporary!(__tmp_165: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_165, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_165 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub static mut _S_arity_97: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Filter {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>
    for std_ranges_views__Filter
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Filter,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_)
    }
}
impl Downcast<std_ranges_views__Filter>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
    ) -> *mut std_ranges_views__Filter {
        (derived_ptr!(__p, std_ranges_views__Filter, __base) as *mut std_ranges_views__Filter)
    }
}
impl std_ranges_views__Filter {
    pub unsafe fn operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_80_30__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__,
        r_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
        p_: LvalueRef<Const<FnPtr<Generic>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Filter);
        let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        let p_ = (p_.as_ptr() as *const FnPtr<Generic>);
        std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__::constructor_2(__return, { let mut __v: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * p_ ) .copy_from() ) ;
        return;
    }
}
pub static mut filter_99: std::cell::LazyCell<std_ranges_views__Filter> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Filter>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_false_
{
    _M_end: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_true_
{
    _M_end: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
pub unsafe fn operator_eq_100(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ );
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_101(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ );
    return ({
        let _a: *const RandomAccessIterator<Vec<libc::c_char>> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<Vec<libc::c_char>> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ , _M_current : RandomAccessIterator<Vec<libc::c_char>> , _M_parent : *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ , current_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ ); return ( { let _f: *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > ) ) ; let _args: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; __invoke_34 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ ); PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_cmp_103(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ );
    return ({
        let _a: *const RandomAccessIterator<Vec<libc::c_char>> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<Vec<libc::c_char>> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ , _M_current : RandomAccessIterator<Vec<libc::c_char>> , _M_parent : *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null() ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ ); return ( { let _f: *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize >  = & ( * ((std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > ) ) ; let _args: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; __invoke_39 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ , pub _M_base : std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , _M_fun : std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ ) -> *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , mut fun_: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ ); { temporary!(__tmp_166: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_166, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_166 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ ); { temporary!(__tmp_167: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_167, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_167 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} }
pub static mut _S_arity_104: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_105: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Transform {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_>
    for std_ranges_views__Transform
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Transform,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_)
    }
}
impl Downcast<std_ranges_views__Transform>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_,
    ) -> *mut std_ranges_views__Transform {
        (derived_ptr!(__p, std_ranges_views__Transform, __base) as *mut std_ranges_views__Transform)
    }
}
impl std_ranges_views__Transform {
    pub unsafe fn operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_84_32__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, f_: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__{
        let this = (this.as_ptr() as *const std_ranges_views__Transform);
        let r_ = (r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
        let f_ = (f_.as_ptr() as *const FnPtr<fn(LvalueRef<Const<Vec<libc::c_char>>>) -> usize>);
        return {
            let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * f_ ) .copy_from() ) ;
            __v
        };
    }
}
pub static mut transform_106: std::cell::LazyCell<std_ranges_views__Transform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Transform>::default() });
pub static mut elements_107: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_108: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub unsafe fn test_b_4_109() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 1, 4, 2,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 6,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([2, 4, 5,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    object!(o, (CxxVector<i32>), |o| Constructor::construct((o), ()));
    std_ranges___merge_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut merge_80)) ) , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut b ) , back_inserter_2 ( LvalueRef ::bind ( & mut o ) , ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    {
        let mut __begin1: RandomAccessIterator<i32> = (o).begin();
        let mut __end1: RandomAccessIterator<i32> = (o).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    CxxVector::clear((&mut o).bind_lvalue());
    std_ranges___set_union_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut set_union_82)) ) , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut b ) , back_inserter_2 ( LvalueRef ::bind ( & mut o ) , ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    std_ranges___set_intersection_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut set_intersection_83)) ) , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut b ) , back_inserter_2 ( LvalueRef ::bind ( & mut o ) , ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    std_ranges___set_difference_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut set_difference_84)) ) , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut b ) , back_inserter_2 ( LvalueRef ::bind ( & mut o ) , ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    {
        let mut __begin1: RandomAccessIterator<i32> = (o).begin();
        let mut __end1: RandomAccessIterator<i32> = (o).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    {
        temporary!(__tmp_168: CxxVector<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (({
                temporary!(
                    __tmp_168,
                    Constructor::construct(
                        (&raw mut __tmp_168),
                        (
                            (&mut (CxxInitializerList::new((&mut ([2, 3,]) as *const i32), 2)))
                                .bind_parameter_object(),
                        )
                    )
                );
                std_ranges___includes_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut includes_81)) ) , LvalueRef ::bind ( & mut a ) , RvalueRef ::bind ( & mut __tmp_168 ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32),
        )
    };
    let mut __decomp_110 : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ = { temporary!(__tmp_169: i32 = ZeroInitialization::zero_init());( { temporary!(__tmp_169 = 3 ); std_ranges___equal_range_fn :: operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut equal_range_79)) ) , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut __tmp_169 ) , <std_ranges_less >::default() , <std_identity >::default() , ) } ) } ;
    object!(l, (RandomAccessIterator<i32>), |l| get_49(
        l,
        RvalueRef::bind(&mut __decomp_110),
    ));
    object!(h, (RandomAccessIterator<i32>), |h| get_50(
        h,
        RvalueRef::bind(&mut __decomp_110),
    ));
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (&mut h).bind_lvalue_const(),
                (&mut l).bind_lvalue_const(),
            );
            __r
        }) as i32),
    );
    {
        temporary!(__tmp_172: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_171: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_174: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            ((match (
                (temporary!(
                    __tmp_171,
                    ({
                        temporary!(__tmp_172 = 3);
                        std_ranges___upper_bound_fn :: operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut upper_bound_78)) ) , &raw mut __tmp_171 , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut __tmp_172 ) , <std_ranges_less >::default() , <std_identity >::default() , )
                    })
                ) as *const RandomAccessIterator<i32>),
                (temporary!(__tmp_174 = (a).begin()) as *const RandomAccessIterator<i32>),
            ) {
                (__tmp_170, __tmp_173) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_170).bind_lvalue_const(),
                        (__tmp_173).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32),
        )
    };
    let mut s : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ = { temporary!(__tmp_175: CxxVector<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_175, Constructor::construct((&raw mut __tmp_175), ((& mut (CxxInitializerList::new(((& mut ([ 3 , 4 , ] )  as *const i32 )), 2) )).bind_parameter_object(),)) ); std_ranges___search_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut search_53)) ) , LvalueRef ::bind ( & mut a ) , RvalueRef ::bind ( & mut __tmp_175 ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) } ) } ;
    {
        temporary!(__tmp_177: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_179: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc:: printf ( c"%d " .as_ptr() as *const libc::c_char , ( ( ( ( match ((temporary!(__tmp_177, std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ :: begin_8 ( LvalueRef::bind(&raw const s ) , &raw mut __tmp_177 , ) ) as *const RandomAccessIterator<i32> ), (temporary!(__tmp_179 = (a ).begin() ) as *const RandomAccessIterator<i32> ),) { (__tmp_176, __tmp_178,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_176 ).bind_lvalue_const(), (__tmp_178 ).bind_lvalue_const()); __r} } } ) ) as i32 ) ) , )
    };
    let mut m : std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = std_ranges___mismatch_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut mismatch_52)) ) , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut b ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (*((Indirection::indirection((&mut m.in1).bind_lvalue_const())).as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_180: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_181: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_180 = 2);
                temporary!(__tmp_181 = 9);
                std_ranges___replace_fn :: operator_call_2_class_std_vector_int__ref_int_int_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut replace_59)) ) , &raw mut __v , LvalueRef ::bind ( & mut a ) , LvalueRef ::bind ( & mut __tmp_180 ) , LvalueRef ::bind ( & mut __tmp_181 ) , <std_identity >::default() , )
            });
        }
    };
    {
        temporary!(__tmp_182: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_182 = 8);
                std_ranges___replace_if_fn :: operator_call_2_class_std_vector_int__ref_int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut replace_if_60)) ) , &raw mut __v , LvalueRef ::bind ( & mut a ) , FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { unsafe { return ( ( x ) == ( 1 ) ) ;
} } ) , LvalueRef ::bind ( & mut __tmp_182 ) , <std_identity >::default() , )
            });
        }
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (a).begin();
        let mut __end1: RandomAccessIterator<i32> = (a).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    {
        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        std_ranges___generate_fn :: operator_call_2_class_std_vector_int__ref_class__lambda_at_ranges_algorithms_cpp_47_18_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut generate_61)) ) , &raw mut __v , LvalueRef ::bind ( & mut b ) , lambda! ( { let n : i32 = 0 ;
} , | | -> i32 { return n .postfix_inc() ;
} ) , ) ;
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (b).begin();
        let mut __end1: RandomAccessIterator<i32> = (b).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    libc:: printf ( c"%d " .as_ptr() as *const libc::c_char , ( ( std_ranges___lexicographical_compare_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut lexicographical_compare_87)) ) , LvalueRef ::bind ( & mut b ) , LvalueRef ::bind ( & mut a ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) as i32 ) ) , ) ;
    {
        temporary!(__tmp_183: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc:: printf ( c"%d " .as_ptr() as *const libc::c_char , ( ( * ((Indirection::indirection((temporary!(__tmp_183, std_ranges___adjacent_find_fn :: operator_call_2_class_std_vector_int__ref_struct_std_identity_struct_std_ranges_equal_to ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut adjacent_find_54)) ) , &raw mut __tmp_183 , LvalueRef ::bind ( & mut o ) , <std_ranges_equal_to >::default() , <std_identity >::default() , ) )).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , )
    };
    {
        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        std_ranges___make_heap_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut make_heap_68)) ) , &raw mut __v , LvalueRef ::bind ( & mut a ) , <std_ranges_less >::default() , <std_identity >::default() , ) ;
    };
    {
        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
        std_ranges___pop_heap_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut pop_heap_66)) ) , &raw mut __v , LvalueRef ::bind ( & mut a ) , <std_ranges_less >::default() , <std_identity >::default() , ) ;
    };
    {
        temporary!(__tmp_184: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_185: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_184 = (a).begin());
                temporary!(
                    __tmp_185,
                    Subtraction::subtraction(
                        (&raw mut __tmp_185),
                        (&mut ((a).end())).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                );
                std_ranges___sort_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut sort_heap_70)) ) , &raw mut __v , ParameterObject::bind(& mut __tmp_184) , ParameterObject::bind(& mut __tmp_185) , <std_ranges_less >::default() , <std_identity >::default() , )
            });
        }
    };
    {
        temporary!(__tmp_186: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                let _r_: *mut CxxVector<i32> = &mut a;
                temporary!(
                    __tmp_186,
                    Addition::addition(
                        (&raw mut __tmp_186),
                        (&mut ((a).begin())).bind_lvalue_const(),
                        (&(2_isize)).bind_lvalue_const()
                    )
                );
                std_ranges___nth_element_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut nth_element_76)) ) , &raw mut __v , LvalueRef ::bind ( _r_ ) , ParameterObject::bind(& mut __tmp_186) , <std_ranges_less >::default() , <std_identity >::default() , )
            });
        }
    };
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (*(a).element((2_usize))),
    );
    let mut __do_while = true;
    'loop_: while __do_while || ( std_ranges___next_permutation_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_permutation_88)) ) , LvalueRef ::bind ( & mut b ) , <std_ranges_less >::default() , <std_identity >::default() , ) . found ) { __do_while = false ;
}
    {
        let mut __begin1: RandomAccessIterator<i32> = (b).begin();
        let mut __end1: RandomAccessIterator<i32> = (b).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    {
        temporary!(__tmp_187: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                let _r_: *mut CxxVector<i32> = &mut v;
                temporary!(
                    __tmp_187,
                    Addition::addition(
                        (&raw mut __tmp_187),
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(2_isize)).bind_lvalue_const()
                    )
                );
                std_ranges___partial_sort_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut partial_sort_74)) ) , &raw mut __v , LvalueRef ::bind ( _r_ ) , ParameterObject::bind(& mut __tmp_187) , <std_ranges_less >::default() , <std_identity >::default() , )
            });
        }
    };
    {
        temporary!(__tmp_188: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_189: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_190: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%d %d %d\n" .as_ptr() as *const libc::c_char , ( (*(v ).element((0_usize ))) ) , ( (*(v ).element((1_usize ))) ) , ( ( * ((( { temporary!(__tmp_188 = 7 ); temporary!(__tmp_189 = 1 ); temporary!(__tmp_190 = 5 ); std_ranges___clamp_fn :: operator_call_1_int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut clamp_85)) ) , LvalueRef ::bind ( & mut __tmp_188 ) , LvalueRef ::bind ( & mut __tmp_189 ) , LvalueRef ::bind ( & mut __tmp_190 ) , <std_ranges_less >::default() , <std_identity >::default() , ) } ) ).as_ptr() as *const i32 ) ) ) , )
    };
}
pub unsafe fn test_b_5_111() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 1, 4, 2,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
        temporary!(__tmp_191: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            (w),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_191 = [
                        std::slice::from_raw_parts(
                            (c"pear".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"pear".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"fig".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"fig".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"apple".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"apple".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>),
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut sort_73)) ) , &raw mut __v , LvalueRef ::bind ( & mut w ) , <std_ranges_less >::default() , FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize >::new ( | s: LvalueRef<Const<Vec<libc::c_char> >>, | -> usize { unsafe { let s = (s.as_ptr() as *const Vec<libc::c_char> ); return ((( * s ) ).len() - 1) ;
} } ) , ) ;
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (w).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (w).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*x).as_ptr()));
        }
    }
    {
        let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut sort_73)) ) , &raw mut __v , LvalueRef ::bind ( & mut w ) , <std_ranges_less >::default() , <std_identity >::default() , ) ;
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (w).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (w).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*x).as_ptr()));
        }
    }
    object!(f, (RandomAccessIterator<Vec<libc::c_char>>), |f| {
        std_ranges___find_if_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_51)) ) , f , LvalueRef ::bind ( & mut w ) , FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> bool >::new ( | x: LvalueRef<Const<Vec<libc::c_char> >>, | -> bool { unsafe { let x = (x.as_ptr() as *const Vec<libc::c_char> ); return basic_string_starts_with_113 ( LvalueRef ::bind ( x ) , c"f" .as_ptr() , ) ;
} } ) , <std_identity >::default() , )
    });
    libc::printf(
        c"%s ".as_ptr() as *const libc::c_char,
        ((*(Indirection::indirection((&mut f).bind_lvalue_const()).as_ptr()).cast_const())
            .as_ptr()),
    );
    {
        temporary!(__tmp_194: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_193: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ = ZeroInitialization::zero_init());
        temporary!(__tmp_192: std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_192,
                ({
                    let _r_: *mut CxxVector<Vec<libc::c_char>> = &mut w;
                    temporary!(
                        __tmp_193 = ({
                            temporary!(
                                __tmp_194 = lambda!(
                                    Generic,
                                    {},
                                    |x: LvalueRef<Vec<libc::c_char>>| -> bool {
                                        let x = (x.as_ptr() as *mut Vec<libc::c_char>);
                                        return (((*x).len() - 1) > (3_usize));
                                    }
                                )
                            );
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_algorithms_cpp_80_30_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut filter_99)) . __base ) , RvalueRef ::bind ( & mut __tmp_194 ) , )
                        })
                    );
                    operator_bitor_94(
                        &raw mut __tmp_192,
                        LvalueRef::bind(_r_),
                        RvalueRef::bind(&mut __tmp_193),
                    )
                })
            );
            std_ranges___for_each_fn :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut for_each_58)) ) , RvalueRef ::bind ( & mut __tmp_192 ) , FnPtr::<fn(LvalueRef<Vec<libc::c_char> >,)>::new ( | x: LvalueRef<Vec<libc::c_char> >, | { unsafe { let x = (x.as_ptr() as *mut Vec<libc::c_char> ); {let __s = ::std::slice::from_raw_parts((c"!" .as_ptr() ), libc::strlen((c"!" .as_ptr() ))).to_vec(); (( * x ) ).append_chars(&__s);} ;
} } ) , <std_identity >::default() , )
        })
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (w).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (w).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*x).as_ptr()));
        }
    }
    let mut len : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ = { temporary!(__tmp_196: FnPtr<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize > = ZeroInitialization::zero_init());temporary!(__tmp_195: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ = ZeroInitialization::zero_init());( { let _r_: *mut CxxVector<Vec<libc::c_char>>  = & mut w ; temporary!(__tmp_195 = ( { temporary!(__tmp_196 = FnPtr::<fn(LvalueRef<Const<Vec<libc::c_char> >>,) -> usize >::new ( | s: LvalueRef<Const<Vec<libc::c_char> >>, | -> usize { unsafe { let s = (s.as_ptr() as *const Vec<libc::c_char> ); return ((( * s ) ).len() - 1) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_algorithms_cpp_84_32_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_106)) . __base ) , RvalueRef ::bind ( & mut __tmp_196 ) , ) } ) ); operator_bitor_95 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_195 ) , ) } ) } ;
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        (({
            let _first: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_  = std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ :: begin_5 ( LvalueRef::bind(&raw mut len ) , ) ;
            let _last: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_  = std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ :: end_8 ( LvalueRef::bind(&raw mut len ) , ) ;
            accumulate_114(_first, _last, 0)
        }) as i32),
    );
    let mut j: std_ranges_iota_view_char__char_ = {
        temporary!(__tmp_197: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_198: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_197 = ('a' as libc::c_char));
            temporary!(__tmp_198 = ('e' as libc::c_char));
            std_ranges_views__Iota::operator_call_2_char_char(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_91)),
                ),
                RvalueRef::bind(&mut __tmp_197),
                RvalueRef::bind(&mut __tmp_198),
            )
        })
    };
    {
        let mut __begin1: std_ranges_iota_view_char__char___Iterator =
            std_ranges_iota_view_char__char_::begin(LvalueRef::bind(&raw const j));
        let mut __end1: std_ranges_iota_view_char__char___Iterator =
            std_ranges_iota_view_char__char_::end_9(LvalueRef::bind(&raw const j));
        'loop_: while !({
            let _x_: *const std_ranges_iota_view_char__char___Iterator = &__begin1;
            operator_eq_89(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut c: libc::c_char =
                    std_ranges_iota_view_char__char___Iterator::operator_deref(LvalueRef::bind(
                        &raw const __begin1,
                    ));
                libc::putchar((c as i32));
            }
            std_ranges_iota_view_char__char___Iterator::operator_inc_5(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    const _: () = assert!(true, "r::range<decltype(j)>");;
    {
        temporary!(__tmp_199: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %d\n".as_ptr() as *const libc::c_char,
            (std_ranges___access__Size::operator_call_2_class_std_vector_int__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_7)),
                ),
                LvalueRef::bind(&mut v),
            )),
            (*((Indirection::indirection(
                (temporary!(
                    __tmp_199,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))
                        ),
                        &raw mut __tmp_199,
                        LvalueRef::bind(&mut v),
                    )
                ))
                .bind_lvalue_const(),
            ))
            .as_ptr() as *mut i32)),
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct It_112 {
    pub n: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_b_4_109();
    test_b_5_111();
    return 0;
}
pub unsafe fn push_heap_63(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !({
            let _lhs_: *mut i32 = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr());
            let _rhs_: *mut i32 = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr());
            comp.spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                .call(LvalueRef::bind(_lhs_), LvalueRef::bind(_rhs_))
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn sift_down_115(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _lhs_: *mut i32 = &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                let _rhs_: *mut i32 = &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                comp.spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                    .call(LvalueRef::bind(_lhs_), LvalueRef::bind(_rhs_))
            })
        {
            child.prefix_inc();
        }
        if !({
            let _lhs_: *mut i32 = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _rhs_: *mut i32 = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            comp.spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                .call(LvalueRef::bind(_lhs_), LvalueRef::bind(_rhs_))
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn pop_heap_65(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_200: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_200,
                    Constructor::construct((&raw mut __tmp_200), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_115(
                    ParameterObject::bind(&mut __tmp_200),
                    _parent,
                    _n,
                    comp.copy_from(),
                )
            })
        };
    }
}
pub unsafe fn make_heap_67(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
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
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_201: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_201,
                        Constructor::construct(
                            (&raw mut __tmp_201),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_115(
                        ParameterObject::bind(&mut __tmp_201),
                        (i as i64),
                        (n as i64),
                        comp.copy_from(),
                    )
                })
            };
        }
    }
}
pub unsafe fn sort_heap_69(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_202: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_203: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_202,
                        Constructor::construct(
                            (&raw mut __tmp_202),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_203,
                        Constructor::construct((&raw mut __tmp_203), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_65(
                        ParameterObject::bind(&mut __tmp_202),
                        ParameterObject::bind(&mut __tmp_203),
                        comp.copy_from(),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_71(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_204: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_205: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_204,
                Constructor::construct((&raw mut __tmp_204), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_205,
                Constructor::construct((&raw mut __tmp_205), ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_116(
                ParameterObject::bind(&mut __tmp_204),
                ParameterObject::bind(&mut __tmp_205),
                comp.copy_from(),
            )
        })
    };
}
pub unsafe fn sort_72(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_206: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_207: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_206,
                Constructor::construct((&raw mut __tmp_206), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_207,
                Constructor::construct((&raw mut __tmp_207), ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_117(
                ParameterObject::bind(&mut __tmp_206),
                ParameterObject::bind(&mut __tmp_207),
                comp.copy_from(),
            )
        })
    };
}
pub unsafe fn stable_sort_generic_116(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_208: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_209: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_208,
                Constructor::construct((&raw mut __tmp_208), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_209,
                Constructor::construct((&raw mut __tmp_209), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<Vec<libc::c_char>>>,
                 b: LvalueRef<Const<Vec<libc::c_char>>>|
                 -> bool {
                    let a = (a.as_ptr() as *const Vec<libc::c_char>);
                    let b = (b.as_ptr() as *const Vec<libc::c_char>);
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<Vec<libc::c_char>>>,
                            LvalueRef<Const<Vec<libc::c_char>>>,
                        ) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_117(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_210: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_211: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_210,
                Constructor::construct((&raw mut __tmp_210), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_211,
                Constructor::construct((&raw mut __tmp_211), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<Vec<libc::c_char>>>,
                 b: LvalueRef<Const<Vec<libc::c_char>>>|
                 -> bool {
                    let a = (a.as_ptr() as *const Vec<libc::c_char>);
                    let b = (b.as_ptr() as *const Vec<libc::c_char>);
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<Vec<libc::c_char>>>,
                            LvalueRef<Const<Vec<libc::c_char>>>,
                        ) -> bool>(6)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_118(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_212: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_213: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_212,
                Constructor::construct((&raw mut __tmp_212), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_213,
                Constructor::construct((&raw mut __tmp_213), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = (a.as_ptr() as *const i32);
                    let b = (b.as_ptr() as *const i32);
                    return (*comp)
                        .spec::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>(7)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn nth_element_75(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: FnPtr<Generic>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let nth = (nth.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_214: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_215: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_214,
                Constructor::construct((&raw mut __tmp_214), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_215,
                Constructor::construct((&raw mut __tmp_215), ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_118(
                ParameterObject::bind(&mut __tmp_214),
                ParameterObject::bind(&mut __tmp_215),
                comp.copy_from(),
            )
        })
    };
}
pub unsafe fn accumulate_114(
    mut first : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_,
    mut last : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_,
    mut init: i32,
) -> i32 {
    'loop_: while !({
        let _x_: *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_  = & first ;
        operator_eq_100(LvalueRef::bind(_x_), LvalueRef::bind(&last))
    }) {
        'for_body: {
            init = ( ( ( ( ( init ) as u64 ) ) . wrapping_add ( std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ) ) as i32 ) ;
        }
        std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    return init;
}
pub unsafe fn ref_96(object: LvalueRef<FnPtr<Generic>>) -> *mut FnPtr<Generic> {
    let object = (object.as_ptr() as *mut FnPtr<Generic>);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn reference_wrapper_operator_Call_31(
    wrapper: LvalueRef<Const<*mut FnPtr<Generic>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> bool {
    let wrapper = (wrapper.as_ptr() as *const *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    return __invoke_32(LvalueRef::bind((*wrapper)), LvalueRef::bind(args));
}
pub unsafe fn __normal_iterator_operator_Spaceship_102(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>);
    let b = (b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (a).bind_lvalue_const(),
                (b).bind_lvalue_const(),
            );
            __r
        }),
        &(0_isize),
    ));
}
pub unsafe fn basic_string_starts_with_113(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut chars: *const libc::c_char,
) -> bool {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    let mut i: usize = 0_usize;
    'loop_: while (((*chars.offset((i) as isize)) as i32) != ((0 as libc::c_char) as i32)) {
        if ((i) == ((*self_).len() - 1))
            || (((&(*self_))[(i)] as i32) != ((*chars.offset((i) as isize)) as i32))
        {
            return false;
        }
        i.prefix_inc();
    }
    return true;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const swap_0);
    std::cell::LazyCell::force(&*&raw const iter_swap_1);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_3);
    std::cell::LazyCell::force(&*&raw const enable_borrowed_range_4);
    std::cell::LazyCell::force(&*&raw const begin_5);
    std::cell::LazyCell::force(&*&raw const end_6);
    std::cell::LazyCell::force(&*&raw const size_7);
    std::cell::LazyCell::force(&*&raw const empty_8);
    std::cell::LazyCell::force(&*&raw const data_9);
    std::cell::LazyCell::force(&*&raw const enable_view_10);
    std::cell::LazyCell::force(&*&raw const enable_view_11);
    std::cell::LazyCell::force(&*&raw const advance_12);
    std::cell::LazyCell::force(&*&raw const distance_13);
    std::cell::LazyCell::force(&*&raw const next_14);
    std::cell::LazyCell::force(&*&raw const prev_15);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_41);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_42);
    std::cell::LazyCell::force(&*&raw const __is_reverse_iterator_43);
    std::cell::LazyCell::force(&*&raw const __is_reverse_iterator_44);
    std::cell::LazyCell::force(&*&raw const __is_move_iterator_45);
    std::cell::LazyCell::force(&*&raw const copy_47);
    std::cell::LazyCell::force(&*&raw const _S_store_size_48);
    std::cell::LazyCell::force(&*&raw const find_if_51);
    std::cell::LazyCell::force(&*&raw const mismatch_52);
    std::cell::LazyCell::force(&*&raw const search_53);
    std::cell::LazyCell::force(&*&raw const adjacent_find_54);
    std::cell::LazyCell::force(&*&raw const for_each_58);
    std::cell::LazyCell::force(&*&raw const replace_59);
    std::cell::LazyCell::force(&*&raw const replace_if_60);
    std::cell::LazyCell::force(&*&raw const generate_61);
    std::cell::LazyCell::force(&*&raw const reverse_62);
    std::cell::LazyCell::force(&*&raw const push_heap_64);
    std::cell::LazyCell::force(&*&raw const pop_heap_66);
    std::cell::LazyCell::force(&*&raw const make_heap_68);
    std::cell::LazyCell::force(&*&raw const sort_heap_70);
    std::cell::LazyCell::force(&*&raw const sort_73);
    std::cell::LazyCell::force(&*&raw const partial_sort_74);
    std::cell::LazyCell::force(&*&raw const nth_element_76);
    std::cell::LazyCell::force(&*&raw const lower_bound_77);
    std::cell::LazyCell::force(&*&raw const upper_bound_78);
    std::cell::LazyCell::force(&*&raw const equal_range_79);
    std::cell::LazyCell::force(&*&raw const merge_80);
    std::cell::LazyCell::force(&*&raw const includes_81);
    std::cell::LazyCell::force(&*&raw const set_union_82);
    std::cell::LazyCell::force(&*&raw const set_intersection_83);
    std::cell::LazyCell::force(&*&raw const set_difference_84);
    std::cell::LazyCell::force(&*&raw const clamp_85);
    std::cell::LazyCell::force(&*&raw const __ptr_to_nonvolatile_86);
    std::cell::LazyCell::force(&*&raw const lexicographical_compare_87);
    std::cell::LazyCell::force(&*&raw const next_permutation_88);
    std::cell::LazyCell::force(&*&raw const iota_91);
    std::cell::LazyCell::force(&*&raw const _S_arity_97);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_98);
    std::cell::LazyCell::force(&*&raw const filter_99);
    std::cell::LazyCell::force(&*&raw const _S_arity_104);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_105);
    std::cell::LazyCell::force(&*&raw const transform_106);
    std::cell::LazyCell::force(&*&raw const elements_107);
    std::cell::LazyCell::force(&*&raw const elements_108);
}
