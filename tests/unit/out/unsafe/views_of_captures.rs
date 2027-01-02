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
pub struct std_unreachable_sentinel_t {
    __empty: EmptyObject,
}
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_1_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_1: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut in_place_index_2: std::cell::LazyCell<std_in_place_index_t_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_1_>::default() });
pub unsafe fn __invoke_3(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_5(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut i32;
    {
        (*f).call(__return, *args);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    args: LvalueRef<Const<i32>>,
) -> i32 {
    let f = f.as_ptr() as *const FnPtr<fn(i32) -> i32>;
    let args = args.as_ptr() as *const i32;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap_4(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
    pub unsafe fn swap_5(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<std_tuple__>>) {
        let this = this.as_ptr() as *const std_tuple__;
        let _a0 = _a0.as_ptr() as *const std_tuple__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_owning_view_class_std_basic_string_char____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_basic_string_char____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_vector_int____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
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
    }    pub unsafe fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::begin_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::begin_6(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec((*t_).as_ptr().cast_mut()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            {
                std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin_9 ( LvalueRef::bind(&raw mut ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::begin_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            {
                std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin_11 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<CxxVector<i32>>,
        t_: LvalueRef<CxxVector<CxxVector<i32>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<CxxVector<i32>>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<i32>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<CxxVector<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::begin_5(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<CxxVector<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::begin_6(LvalueRef::bind(&raw const (*t_)));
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
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_owning_view_class_std_basic_string_char____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_basic_string_char____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_vector_int____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::end_9(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::end_9(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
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
    }    pub unsafe fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::end_10 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::end_8(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec(
                    (*t_).as_ptr().add((*t_).len() - 1).cast_mut(),
                ));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            {
                std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end_10 ( LvalueRef::bind(&raw mut ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::end_10 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            {
                std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end_12 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<CxxVector<i32>>,
        t_: LvalueRef<CxxVector<CxxVector<i32>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<CxxVector<i32>>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<i32>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<CxxVector<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::end_7(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<CxxVector<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_int_;
        {
            {
                return std_ranges_single_view_int_::end_8(LvalueRef::bind(&raw const (*t_)));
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
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                return (*t_).len() - 1;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Data {
    __empty: EmptyObject,
}
impl std_ranges___access__Data {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            return (*t_).as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut begin_9: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_10: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_11: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_12: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_13: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_tuple____ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_int__int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65___
{
    __empty: EmptyObject,
}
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
pub struct std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CBegin {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CEnd {
    __empty: EmptyObject,
}
pub static mut cbegin_14: std::cell::LazyCell<std_ranges___access__CBegin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CBegin>::default() });
pub static mut cend_15: std::cell::LazyCell<std_ranges___access__CEnd> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CEnd>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_16: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_17: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __cpp2rust_construct_18(
    object: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    args: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
) {
    let object = object.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    construct_at_19(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_20(
    object: LvalueRef<RandomAccessIterator<libc::c_char>>,
    args: RvalueRef<RandomAccessIterator<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let args = args.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    construct_at_21(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_22(
    object: LvalueRef<*mut libc::c_char>,
    args: RvalueRef<*mut libc::c_char>,
) {
    let object = object.as_ptr() as *mut *mut libc::c_char;
    let args = args.as_ptr() as *mut *mut libc::c_char;
    construct_at_23(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_24(
    object: LvalueRef<RandomAccessIterator<i32>>,
    args: RvalueRef<RandomAccessIterator<i32>>,
) {
    let object = object.as_ptr() as *mut RandomAccessIterator<i32>;
    let args = args.as_ptr() as *mut RandomAccessIterator<i32>;
    construct_at_25(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_26(object: LvalueRef<*mut i32>) {
    let object = object.as_ptr() as *mut *mut i32;
    construct_at_27(object);
}
pub unsafe fn __cpp2rust_construct_28(object: LvalueRef<*mut i32>, args: RvalueRef<*mut i32>) {
    let object = object.as_ptr() as *mut *mut i32;
    let args = args.as_ptr() as *mut *mut i32;
    construct_at_29(object, RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_construct_30(
    object: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    args: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
) {
    let object = object.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    construct_at_31(object, LvalueRef::bind(args));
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
impl std_optional__lambda_at_views_of_captures_cpp_15_65__ {
    pub unsafe fn constructor_6_1(
        this: *mut Self,
        value: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let value = value.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_0)  , RvalueRef::bind(value )) ;
    }
}
static mut trivial__34: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional__lambda_at_views_of_captures_cpp_15_65__ {
    pub __base: std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_,
}
impl std_optional__lambda_at_views_of_captures_cpp_15_65__ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_optional__lambda_at_views_of_captures_cpp_15_65__>>,
    ) {
        let other = other.as_ptr() as *const std_optional__lambda_at_views_of_captures_cpp_15_65__;
        std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_::constructor_1(&raw mut (*this).__base) ;
        if (*other).__base.has_value_ {
            std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_const_class__lambda_at_views_of_captures_cpp_15_65__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_32 . value_ ).cast_mut().cast::<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> >()) ) , ) ;
        }
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_optional__lambda_at_views_of_captures_cpp_15_65__>,
    ) {
        let other = other.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_::constructor_1(&raw mut (*this).__base) ;
        if (*other).__base.has_value_ {
            std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( & mut (*(&raw const ( * other ) . __base . anon_32 . value_ ).cast_mut().cast::<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> >()) ) , ) ;
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_32.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
            ));
        }
    }
    pub unsafe fn operator_deref_24(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>> {
        let this = this.as_ptr() as *const std_optional__lambda_at_views_of_captures_cpp_15_65__;
        return LvalueRef::bind(
            &(*(&raw const (*this).__base.anon_32.value_)
                .cast_mut()
                .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
        );
    }
    pub unsafe fn operator_deref_25(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>> {
        let this = this.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_32.value_)
                .cast_mut()
                .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
        );
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_optional__lambda_at_views_of_captures_cpp_15_65__;
        return (*this).__base.has_value_;
    }
    pub unsafe fn emplace_18_const_class__lambda_at_views_of_captures_cpp_15_65__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
    ) -> LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>> {
        let this = this.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        let args = args.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(this));
        std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_const_class__lambda_at_views_of_captures_cpp_15_65__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( args ) , ) ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_32.value_)
                .cast_mut()
                .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
        );
    }
    pub unsafe fn emplace_18_class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>> {
        let this = this.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        let args = args.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(this));
        std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        return LvalueRef::bind(
            &mut (*(&raw const (*this).__base.anon_32.value_)
                .cast_mut()
                .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
        );
    }
    unsafe fn construct_47_class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let this = this.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        let args = args.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        __cpp2rust_construct_18(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_32.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_47_const_class__lambda_at_views_of_captures_cpp_15_65__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
    ) {
        let this = this.as_ptr() as *mut std_optional__lambda_at_views_of_captures_cpp_15_65__;
        let args = args.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        __cpp2rust_construct_30(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_32.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_in_place_t,
        args: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let args = args.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        (&raw mut (*this).anon_32).write(anon_32 {
            value_: ::std::mem::ManuallyDrop::new((*args).move_from()),
        });
        (&raw mut (*this).has_value_).write(true);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_32 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
}
impl Default for anon_32 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_ {
    pub anon_32: anon_32,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_32).write(anon_32 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible
    for std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_32.value_)
                    .cast_mut()
                    .cast::<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_32));
    }
}
impl std_optional__lambda_at_views_of_captures_cpp_15_65__ {}
pub static mut variant_npos_41: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, ) { std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  ) ;
} }
static mut __trivial_42: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_45: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_54: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn valueless_by_exception ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return   (   ( * this ) . __base . __index as i32   ) == (   ( (18446744073709551615 as usize ) as u8 ) as i32   )   ;
} pub unsafe fn index ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return if std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
} pub unsafe fn emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) -> LvalueRef<RandomAccessIterator<libc::c_char> > { let this =  this.as_ptr() as *mut std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; ;
;
{ std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
} return LvalueRef ::bind (  (__cpp2rust_alternative_57 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) ;
} pub unsafe fn emplace_12_0_char_ptr_0 ( this: LvalueRef<Self> , args: RvalueRef<*mut libc::c_char >, ) -> LvalueRef<*mut libc::c_char > { let this =  this.as_ptr() as *mut std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut *mut libc::c_char  ; ;
;
{ std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_0_char_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
} return LvalueRef ::bind (  (__cpp2rust_alternative_58 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut *mut libc::c_char   ) ;
} unsafe fn __construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; ;
;
{ } __cpp2rust_construct_20 ( LvalueRef ::bind (  (__cpp2rust_alternative_57 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) , RvalueRef ::bind ( args ) , ) ;
( * this ) . __base . __index =   1_u64 as u8   ;
} unsafe fn __construct_19_0_char_ptr ( this: LvalueRef<Self> , args: RvalueRef<*mut libc::c_char >, ) { let this =  this.as_ptr() as *mut std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut *mut libc::c_char  ; ;
;
{ } __cpp2rust_construct_22 ( LvalueRef ::bind (  (__cpp2rust_alternative_58 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut *mut libc::c_char   ) , RvalueRef ::bind ( args ) , ) ;
( * this ) . __base . __index =   0_u64 as u8   ;
} }
impl std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, ) { std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  ) ;
} }
static mut __trivial_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_63: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn valueless_by_exception ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return   (   ( * this ) . __base . __index as i32   ) == (   ( (18446744073709551615 as usize ) as u8 ) as i32   )   ;
} pub unsafe fn index ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return if std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
} pub unsafe fn emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) -> LvalueRef<RandomAccessIterator<libc::c_char> > { let this =  this.as_ptr() as *mut std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; ;
;
{ std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
} return LvalueRef ::bind (  (__cpp2rust_alternative_64 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) ;
} pub unsafe fn emplace_12_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) -> LvalueRef<RandomAccessIterator<libc::c_char> > { let this =  this.as_ptr() as *mut std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; ;
;
{ std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
} return LvalueRef ::bind (  (__cpp2rust_alternative_65 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) ;
} unsafe fn __construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; ;
;
{ } __cpp2rust_construct_20 ( LvalueRef ::bind (  (__cpp2rust_alternative_64 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) , RvalueRef ::bind ( args ) , ) ;
( * this ) . __base . __index =   1_u64 as u8   ;
} unsafe fn __construct_19_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; ;
;
{ } __cpp2rust_construct_20 ( LvalueRef ::bind (  (__cpp2rust_alternative_65 ( LvalueRef ::bind ( & mut ( * this ) . __base . __all ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) , RvalueRef ::bind ( args ) , ) ;
( * this ) . __base . __index =   0_u64 as u8   ;
} }
impl
    std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  ) ;
    }
}
static mut __trivial_66: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_69: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_72: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_75: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_78: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub __base : std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl
    std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        return ((*this).__base.__index as i32) == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub unsafe fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        return if std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::valueless_by_exception ( LvalueRef::bind(this ) , ) {  18446744073709551615 as usize   } else {   ( * this ) . __base . __index as usize   } ;
    }
    pub unsafe fn emplace_12_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0(
        this: LvalueRef<Self>,
        args: RvalueRef<RandomAccessIterator<i32>>,
    ) -> LvalueRef<RandomAccessIterator<i32>> {
        let this =  this.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let args = args.as_ptr() as *mut RandomAccessIterator<i32>;
        {
            std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__construct_19_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut RandomAccessIterator<i32>,
        );
    }
    pub unsafe fn emplace_12_0_0(this: LvalueRef<Self>) -> LvalueRef<*mut i32> {
        let this =  this.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        {
            std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__construct_19_0 ( LvalueRef::bind(this ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut i32,
        );
    }
    pub unsafe fn emplace_12_0_int_ptr_0(
        this: LvalueRef<Self>,
        args: RvalueRef<*mut i32>,
    ) -> LvalueRef<*mut i32> {
        let this =  this.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let args = args.as_ptr() as *mut *mut i32;
        {
            std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__construct_19_0_int_ptr ( LvalueRef::bind(this ) , RvalueRef ::bind ( args ) , ) ;
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut i32,
        );
    }
    unsafe fn __construct_19_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Self>,
        args: RvalueRef<RandomAccessIterator<i32>>,
    ) {
        let this =  this.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let args = args.as_ptr() as *mut RandomAccessIterator<i32>;
        {}
        __cpp2rust_construct_24(
            LvalueRef::bind(
                (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut RandomAccessIterator<i32>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        {}
        __cpp2rust_construct_26(LvalueRef::bind(
            (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut *mut i32,
        ));
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_0_int_ptr(this: LvalueRef<Self>, args: RvalueRef<*mut i32>) {
        let this =  this.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let args = args.as_ptr() as *mut *mut i32;
        {}
        __cpp2rust_construct_28(
            LvalueRef::bind(
                (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
}
impl std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, ) { std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  ) ;
} }
static mut __trivial_83: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_87: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_89: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_91: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, ) { std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  ) ;
} }
static mut __trivial_93: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_95: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_97: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_101: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn construct_1(this: *mut Self, ) { std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2_1(&raw mut (*this).__base,  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  ) ;
} }
static mut __trivial_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copies_105: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __moves_107: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_109: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_111: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub __base : std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
pub static mut variant_size_v_113: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (2 as u64) as usize });
pub static mut __cpp2rust_moves_into_variant_115: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_117: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_118: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_moves_into_variant_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_120: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((true)
                && ((::std::mem::size_of::<RandomAccessIterator<libc::c_char>>()) <= (256_usize)))
                || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_124: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<*mut libc::c_char>()) <= (256_usize)))
                || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_128: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((true)
                && ((::std::mem::size_of::<RandomAccessIterator<libc::c_char>>()) <= (256_usize)))
                || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_129: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (false)
            || ((((true) && ((::std::mem::size_of::<RandomAccessIterator<i32>>()) <= (256_usize)))
                || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_133: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<*mut i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_44: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_43: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_68: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_67: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_94: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { first : std::ptr::null_mut() } ); } }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_2(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<*mut libc::c_char >, ) { let args =  args.as_ptr() as *mut *mut libc::c_char  ; this.write(std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { first : ( * args ) } ); } }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_3(this: *mut Self, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(args )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub none : libc::c_char , pub first : *mut libc::c_char , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , }
impl Clone for std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; this.write(unsafe { std::mem::zeroed() }); Constructor::construct( (&raw const (*this).first).cast_mut().cast::<RandomAccessIterator<libc::c_char> >() , ((args ).bind_rvalue(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<RandomAccessIterator<libc::c_char>>,
    pub rest: std___cpp2rust_union_true_,
}
impl Clone for std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { first : ::std::mem::ManuallyDrop::new ( RandomAccessIterator::default() ) } ); } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_2(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; this.write(unsafe { std::mem::zeroed() }); Constructor::construct( (&raw const (*this).first).cast_mut().cast::<RandomAccessIterator<libc::c_char> >() , ((args ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_3(this: *mut Self, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let args =  args.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(args )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub none : libc::c_char , pub first : ::std::mem::ManuallyDrop< RandomAccessIterator<libc::c_char> > , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , }
impl Clone for std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { first : std::ptr::null_mut() } ); } }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn construct_2(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<*mut i32 >, ) { let args =  args.as_ptr() as *mut *mut i32  ; this.write(std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { first : ( * args ) } ); } }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn construct_3(this: *mut Self, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<RandomAccessIterator<i32> >, ) { let args =  args.as_ptr() as *mut RandomAccessIterator<i32>  ; this.write(unsafe { std::mem::zeroed() }); std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1((&raw const (*this).rest).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >(),  *std::cell::LazyCell::force_mut(&mut *&raw mut in_place_index_1)  , RvalueRef::bind(args )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub none : libc::c_char , pub first : *mut i32 , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > , }
impl Clone for std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<RandomAccessIterator<i32> >, ) { let args =  args.as_ptr() as *mut RandomAccessIterator<i32>  ; this.write(unsafe { std::mem::zeroed() }); Constructor::construct( (&raw const (*this).first).cast_mut().cast::<RandomAccessIterator<i32> >() , ((args ).bind_rvalue(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<RandomAccessIterator<i32>>,
    pub rest: std___cpp2rust_union_true_,
}
impl Clone for std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { first : std::ptr::null() } ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub none : libc::c_char , pub first : *const libc::c_char , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , }
impl Clone for std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { first : ::std::mem::ManuallyDrop::new ( RandomAccessIterator::default() ) } ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub none : libc::c_char , pub first : ::std::mem::ManuallyDrop< RandomAccessIterator<libc::c_char> > , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , }
impl Clone for std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn construct_1(this: *mut Self, mut _a0 : std_in_place_index_t_0_ , ) { this.write(std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { first : std::ptr::null() } ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub none : libc::c_char , pub first : *const i32 , pub rest : ::std::mem::ManuallyDrop< std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > , }
impl Clone for std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn clone(&self) -> Self { unsafe { std::ptr::read(self) } } }
impl std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
pub unsafe fn __cpp2rust_alternative_57(
    all: LvalueRef<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_172 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >()) ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_172(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<RandomAccessIterator<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_58(
    all: LvalueRef<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<*mut libc::c_char> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_173(
    all: LvalueRef<Const<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<*mut libc::c_char>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_174(
    all: LvalueRef<Const<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_175 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >()) ) , ) ).as_ptr() as *const RandomAccessIterator<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_175(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<RandomAccessIterator<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_64(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_172 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >()) ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_65(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<RandomAccessIterator<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_176(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<RandomAccessIterator<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_177(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_175 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >()) ) , ) ).as_ptr() as *const RandomAccessIterator<libc::c_char>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_178 ( LvalueRef ::bind ( & mut (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >()) ) , ) ).as_ptr() as *mut RandomAccessIterator<i32>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_178(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<RandomAccessIterator<i32>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_82(
    all: LvalueRef<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<*mut i32> {
    let all =  all.as_ptr() as *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_179(
    all: LvalueRef<Const<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        return LvalueRef ::bind (  (__cpp2rust_alternative_180 ( LvalueRef ::bind ( & (*(&raw const ( * all ) . rest ).cast_mut().cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >()) ) , ) ).as_ptr() as *const RandomAccessIterator<i32>   ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_180(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<RandomAccessIterator<i32>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_181(
    all: LvalueRef<Const<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<*mut i32>> {
    let all =  all.as_ptr() as *const std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this).__all, index ) ;
(&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __all : std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; ( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
} }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this).__all, index ) ;
(&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __all : std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; ( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
} }
impl std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(&raw mut (*this).__all, index ) ;
(&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub __all : std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ; ( * this ) . __index =   (18446744073709551615 as usize ) as u8   ;
} }
impl std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this).__all, index ) ;
(&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __all : std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this).__all, index ) ;
(&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __all : std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(&raw mut (*this).__all, index ) ;
(&raw mut (*this).__index).write(  0_u64 as u8   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub __all : std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl
    std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
}
impl std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
pub unsafe fn get_182(
    v: LvalueRef<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<*mut libc::c_char> {
    let v =  v.as_ptr() as *mut std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_58(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut *mut libc::c_char,
    );
}
pub unsafe fn get_183(
    v: LvalueRef<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let v =  v.as_ptr() as *mut std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_57(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut RandomAccessIterator<libc::c_char>,
    );
}
pub unsafe fn get_184(
    v: LvalueRef<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let v =  v.as_ptr() as *mut std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_65(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut RandomAccessIterator<libc::c_char>,
    );
}
pub unsafe fn get_185(
    v: LvalueRef<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let v =  v.as_ptr() as *mut std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_64(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut RandomAccessIterator<libc::c_char>,
    );
}
pub unsafe fn get_186(
    v: LvalueRef<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<*mut i32> {
    let v =  v.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_82(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut *mut i32,
    );
}
pub unsafe fn get_187(
    v: LvalueRef<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let v =  v.as_ptr() as *mut std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_81(LvalueRef::bind(&mut (*v).__base.__all))).as_ptr()
            as *mut RandomAccessIterator<i32>,
    );
}
pub unsafe fn get_188(
    v: LvalueRef<Const<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<*mut libc::c_char>> {
    let v =  v.as_ptr() as *const std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_173(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const *mut libc::c_char,
    );
}
pub unsafe fn get_189(
    v: LvalueRef<Const<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let v =  v.as_ptr() as *const std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_174(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const RandomAccessIterator<libc::c_char>,
    );
}
pub unsafe fn get_190(
    v: LvalueRef<Const<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let v =  v.as_ptr() as *const std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_176(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const RandomAccessIterator<libc::c_char>,
    );
}
pub unsafe fn get_191(
    v: LvalueRef<Const<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let v =  v.as_ptr() as *const std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_177(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const RandomAccessIterator<libc::c_char>,
    );
}
pub unsafe fn get_192(
    v: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<*mut i32>> {
    let v =  v.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   0_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_181(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const *mut i32,
    );
}
pub unsafe fn get_193(
    v: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let v =  v.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * v ) ) , ) ) != (   1_u64 as usize   )   { std::process::abort() ;
}
    return LvalueRef::bind(
        (__cpp2rust_alternative_179(LvalueRef::bind(&(*v).__base.__all))).as_ptr()
            as *const RandomAccessIterator<i32>,
    );
}
pub unsafe fn __cpp2rust_variant_equal_194(
    a: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {
        if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * a ) ) , ) ) != (   0_u64 as usize   )   { return __cpp2rust_variant_equal_195 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ;
}
    }
    return (*((get_192(LvalueRef::bind(a))).as_ptr() as *const *mut i32))
        == (*((get_192(LvalueRef::bind(b))).as_ptr() as *const *mut i32));
}
pub unsafe fn __cpp2rust_variant_equal_195(
    a: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    {}
    return Cpp17EqualityComparable::is_equal(
        ((get_193(LvalueRef::bind(a))).as_ptr() as *const RandomAccessIterator<i32>)
            .bind_lvalue_const(),
        ((get_193(LvalueRef::bind(b))).as_ptr() as *const RandomAccessIterator<i32>)
            .bind_lvalue_const(),
    );
}
pub unsafe fn operator_eq_196(
    a: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * a ) ) , ) ) != ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * b ) ) , ) )   { return false ;
}
    return ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::valueless_by_exception ( LvalueRef::bind(&raw const ( * a ) ) , ) ) || ( __cpp2rust_variant_equal_194 ( LvalueRef ::bind ( a ) , LvalueRef ::bind ( b ) , ) ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__
{
    pub _M_f: *mut FnPtr<Generic>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2
{
    pub _M_f: *mut FnPtr<Generic>,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub value: *mut Vec<libc::c_char>,
}
impl std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub value : *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub value : *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______
{
    pub value: *mut RandomAccessIterator<CxxVector<i32>>,
}
impl std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub _M_payload : std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false__ref ( this: LvalueRef<Self> , mut f : std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__ , arg: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let arg =  arg.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ; ( * this ) . _M_payload . value = { let __p: *mut Vec<libc::c_char>  = Box::leak(Box::new(<Vec<libc::c_char> >::zero_init())); ( * f . _M_f ) .spec::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,)>(0) .call ( __p , LvalueRef ::bind ( arg ) , ) ;
__p } ;
( * this ) . _M_engaged = true ;
} pub unsafe fn _M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false__ref ( this: LvalueRef<Self> , mut f : std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2 , arg: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let arg =  arg.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ; ( * this ) . _M_payload . value = { let __p: *mut Vec<libc::c_char>  = Box::leak(Box::new(<Vec<libc::c_char> >::zero_init())); ( * f . _M_f ) .spec::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,)>(0) .call ( __p , LvalueRef ::bind ( arg ) , ) ;
__p } ;
( * this ) . _M_engaged = true ;
} }
impl Default for std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { _M_payload : <std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub _M_payload : std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { _M_payload : <std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub _M_payload : std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_get(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *const std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*(*this)._M_payload._M_payload.value));
    }
    pub unsafe fn _M_reset(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            let __p = (*this)._M_payload._M_payload.value;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this)._M_payload._M_payload.value = std::ptr::null_mut();
        (*this)._M_payload._M_engaged = false;
    }
}
impl Destructible
    for std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            let __p = (*this)._M_payload._M_payload.value;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        unsafe {
            std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ { _M_payload : <std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ , }
impl std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ , }
impl std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub _M_payload : std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , }
impl std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { unsafe { std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { _M_payload : <std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_std_tuple___ {
    _M_value: std_tuple__,
}
impl std_ranges___detail___box_std_tuple___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_ptr() as *mut std_tuple__;
        (&raw mut (*this)._M_value).write(*t_);
    }
}
impl Default for std_ranges___detail___box_std_tuple___ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail___box_std_tuple___ {
                _M_value: <std_tuple__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    pub __base: std_optional__lambda_at_views_of_captures_cpp_15_65__,
}
impl std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__;
        std_optional__lambda_at_views_of_captures_cpp_15_65__::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__;
        std_optional__lambda_at_views_of_captures_cpp_15_65__::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        __a0: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let __a0 = __a0.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        std_optional__lambda_at_views_of_captures_cpp_15_65__::constructor_6_1(
            &raw mut (*this).__base,
            RvalueRef::bind(__a0),
        );
    }
}
impl CopyAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        that_: LvalueRef<Const<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__;
        let that_ = that_.as_ptr()
            as *const std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__;
        if ((this).cast_const()) != (that_) {
            if std_optional__lambda_at_views_of_captures_cpp_15_65__::to_bool(LvalueRef::bind(
                &raw const (*that_).__base,
            )) {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::emplace_18_const_class__lambda_at_views_of_captures_cpp_15_65__ref ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( & ( * ((std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * that_ ) . __base ) , ) ).as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ) , ) ;
            } else {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(
                    &raw mut (*this).__base,
                ));
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        that_: RvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__;
        let that_ = that_.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__;
        if (this) != (that_) {
            if std_optional__lambda_at_views_of_captures_cpp_15_65__::to_bool(LvalueRef::bind(
                &raw const (*that_).__base,
            )) {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::emplace_18_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(&raw mut ( * this ) . __base ) , RvalueRef ::bind ( & mut ( * ((std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_25 ( LvalueRef::bind(&raw mut ( * that_ ) . __base ) , ) ).as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ) , ) ;
            } else {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(
                    &raw mut (*this).__base,
                ));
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
pub struct std_ranges___detail___box_char_ {
    _M_value: libc::c_char,
}
impl std_ranges___detail___box_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<libc::c_char>) {
        let t_ = t_.as_ptr() as *mut libc::c_char;
        (&raw mut (*this)._M_value).write(*t_);
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges___detail___box_char_;
        return &mut (*this)._M_value;
    }
    pub unsafe fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___detail___box_char_;
        return &(*this)._M_value;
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
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    pub _M_value: FnPtr<fn(*mut Vec<libc::c_char>, i32)>,
}
impl std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        t_: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let t_ = t_.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>> {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__;
        return LvalueRef::bind(&(*this)._M_value);
    }
}
impl CopyAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        that_: LvalueRef<Const<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__>>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__;
        let that_ = that_.as_ptr()
            as *const std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__;
        const _: () = assert!(true, "is_nothrow_copy_constructible_v<_Tp>");;
        if ((this).cast_const()) != (that_) {
            construct_at_197 (  & mut ( * this ) . _M_value   , LvalueRef ::bind ( & ( * ((std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * that_ ) ) , ) ).as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        that_: RvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__;
        let that_ = that_.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__;
        const _: () = assert!(true, "is_nothrow_move_constructible_v<_Tp>");;
        if (this) != (that_) {
            construct_at_198 (  & mut ( * this ) . _M_value   , RvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * that_ ) ) , ) ).as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_int_ {
    _M_value: i32,
}
impl std_ranges___detail___box_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<i32>) {
        let t_ = t_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_value).write(*t_);
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges___detail___box_int_;
        return &mut (*this)._M_value;
    }
    pub unsafe fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges___detail___box_int_;
        return &(*this)._M_value;
    }
}
impl Default for std_ranges___detail___box_int_ {
    fn default() -> Self {
        unsafe { std_ranges___detail___box_int_ { _M_value: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    _M_value: (Vec<libc::c_char>, i32),
}
impl std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_value).write((vec![0], 0_i32) ); } pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let t_ =  t_.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; Constructor::construct( &raw mut (*this)._M_value , ((t_ ).bind_rvalue(),)) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; Constructor::construct( &raw mut (*this)._M_value , ((& mut ( * _a0 ) . _M_value ).bind_rvalue(),)) ;
} pub unsafe fn operator_arrow_16 ( this: LvalueRef<Self> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *mut std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; return  & mut ( * this ) . _M_value   ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ {
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
            unsafe {
                return (i) + (1);
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let t_ = t_.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> i32>> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__;
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_std_tuple___ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_std_tuple____>,
    _M_value: std_ranges___detail___box_std_tuple___,
}
impl std_ranges_single_view_std_tuple___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_ptr() as *mut std_tuple__;
        std_ranges___detail___box_std_tuple___::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
}
impl Default for std_ranges_single_view_std_tuple___ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_std_tuple___ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default(),
                ),
                _M_value: <std_ranges___detail___box_std_tuple___>::default(),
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
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<libc::c_char>) {
        let t_ = t_.as_ptr() as *mut libc::c_char;
        std_ranges___detail___box_char_::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
    pub unsafe fn begin_5(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_10(LvalueRef::bind(this));
    }
    pub unsafe fn begin_6(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_11(LvalueRef::bind(this));
    }
    pub unsafe fn end_7(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_10(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn end_8(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_11(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges___detail___box_char_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
    pub unsafe fn data_11(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges_single_view_char_;
        return std_ranges___detail___box_char_::operator_arrow_17(LvalueRef::bind(
            &raw const (*this)._M_value,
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_int_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_int__>,
    _M_value: std_ranges___detail___box_int_,
}
impl std_ranges_single_view_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<i32>) {
        let t_ = t_.as_ptr() as *mut i32;
        std_ranges___detail___box_int_::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
    pub unsafe fn begin_5(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_10(LvalueRef::bind(this));
    }
    pub unsafe fn begin_6(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_11(LvalueRef::bind(this));
    }
    pub unsafe fn end_7(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_10(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn end_8(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges_single_view_int_;
        return std_ranges_single_view_int_::data_11(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_ranges_single_view_int_;
        return std_ranges___detail___box_int_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
    pub unsafe fn data_11(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_ranges_single_view_int_;
        return std_ranges___detail___box_int_::operator_arrow_17(LvalueRef::bind(
            &raw const (*this)._M_value,
        ));
    }
}
impl Default for std_ranges_single_view_int_ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_int_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_int__>::default(),
                ),
                _M_value: <std_ranges___detail___box_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > , _M_value : std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , }
impl std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1(&raw mut (*this)._M_value) ;
} pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let t_ =  t_.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_3(&raw mut (*this)._M_value, RvalueRef::bind(t_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *mut std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; return std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::data_10 ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn end_7 ( this: LvalueRef<Self> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *mut std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; return std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::data_10 ( LvalueRef::bind(this ) , ) . offset ( ( 1 ) as isize ) ;
} pub unsafe fn data_10 ( this: LvalueRef<Self> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *mut std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; return std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::operator_arrow_16 ( LvalueRef::bind(&raw mut ( * this ) . _M_value ) , ) ;
} pub unsafe fn constructor_7(this: *mut Self, _a0: RvalueRef<std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_6(&raw mut (*this)._M_value, RvalueRef::bind(& mut ( * _a0 ) . _M_value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int___Sentinel {
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_int__int___Sentinel {
    fn default() -> Self {
        unsafe { std_ranges_iota_view_int__int___Sentinel { _M_bound: 0_i32 } }
    }
}
pub unsafe fn operator_eq_199(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return ((*x_)._M_value) == ((*y_)._M_value);
}
pub unsafe fn operator_cmp_200(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value),
        &((*y_)._M_value),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int___Iterator {
    pub __base: EmptyBase<std_ranges___detail___iota_view_iter_cat_int_>,
    _M_value: i32,
}
impl std_ranges_iota_view_int__int___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: i32) {
        (&raw mut (*this)._M_value).write(value_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
        return (*this)._M_value;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        (*this)._M_value.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_iota_view_int__int___Iterator {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_iota_view_int__int___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_int__int___Iterator {
                __base: EmptyBase::new(<std_ranges___detail___iota_view_iter_cat_int_>::default()),
                _M_value: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_iota_view_int__int__>,
    _M_value: i32,
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value_: i32, mut bound_: i32) {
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
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int___Iterator::constructor_2(&raw mut __v, (*this)._M_value);
            __v
        };
    }
    pub unsafe fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int___Iterator::constructor_2(&raw mut __v, (*this)._M_bound);
            __v
        };
    }
}
impl Default for std_ranges_iota_view_int__int_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_int__int_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_iota_view_int__int__>::default(),
                ),
                _M_value: 0_i32,
                _M_bound: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Single {
    __empty: EmptyObject,
}
impl std_ranges_views__Single {
    pub unsafe fn operator_call_1_class_std_tuple__(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<std_tuple__>,
    ) -> std_ranges_single_view_std_tuple___ {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut std_tuple__;
        return {
            let mut __v: std_ranges_single_view_std_tuple___ = ZeroInitialization::zero_init();
            std_ranges_single_view_std_tuple___::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
    pub unsafe fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<libc::c_char>,
    ) -> std_ranges_single_view_char_ {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut libc::c_char;
        return {
            let mut __v: std_ranges_single_view_char_ = ZeroInitialization::zero_init();
            std_ranges_single_view_char_::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
    ) -> std_ranges_single_view_int_ {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_single_view_int_ = ZeroInitialization::zero_init();
            std_ranges_single_view_int_::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
    pub unsafe fn operator_call_1_struct_std_pair_class_std_basic_string_char___int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__,
        e_: RvalueRef<(Vec<libc::c_char>, i32)>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut (Vec<libc::c_char>, i32);
        std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_3(__return, RvalueRef::bind(e_ )) ;
        return;
    }
}
pub static mut single_201: std::cell::LazyCell<std_ranges_views__Single> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Single>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Iota {
    __empty: EmptyObject,
}
impl std_ranges_views__Iota {
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
        f_: RvalueRef<i32>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.as_ptr() as *const std_ranges_views__Iota;
        let e_ = e_.as_ptr() as *mut i32;
        let f_ = f_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int_::constructor_3(&raw mut __v, *e_, *f_);
            __v
        };
    }
}
pub static mut iota_202: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false____0_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false____0_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int________0_
{
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)>  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65___ > , pub _M_arg : FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__  ; (&raw mut (*this)._M_arg).write(( * _a0 ) . _M_arg .move_from() ); } pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__Transform__class__lambda_at_views_of_captures_cpp_15_65___class_std_ranges_iota_view_int__int_ ( __return: *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >, r_: RvalueRef<std_ranges_iota_view_int__int_ >, ) { let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__  ; let r_ =  r_.as_ptr() as *mut std_ranges_iota_view_int__int_  ; { temporary!(__tmp_0: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_ranges_iota_view_int__int__class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = <std_ranges_views__Transform >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , RvalueRef ::bind ( & mut ( * self__ ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<libc::c_char>) {
        let arg_ = arg_.as_ptr() as *mut libc::c_char;
        (&raw mut (*this)._M_arg).write(*arg_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char__ > , pub _M_arg : libc::c_char , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {
    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    ) {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        {
            temporary!(__tmp_1: std_ranges_views__JoinWith = ZeroInitialization::zero_init());
            std_ranges_views__JoinWith :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___const_char_ref ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = <std_ranges_views__JoinWith >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , )
        };
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)>  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65___ > , pub _M_arg : FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int_ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_iota_view_int__int_ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__  ; let r_ =  r_.as_ptr() as *mut std_ranges_iota_view_int__int_  ; return { temporary!(__tmp_2: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_ranges_iota_view_int__int__const_class__lambda_at_views_of_captures_cpp_20_65__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = <std_ranges_views__Transform >::default() ) ) ) ) , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<Vec<libc::c_char> >, ) { let arg_ =  arg_.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this)._M_arg).write(std::mem::replace( &mut ( * arg_ )  , vec![0]) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , pub _M_arg : Vec<libc::c_char> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this)._M_arg).write(std::mem::replace( &mut ( * _a0 ) . _M_arg  , vec![0]) ); } pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__JoinWith__class_std_basic_string_char____class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__ ( __return: *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) { let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ; { temporary!(__tmp_3: std_ranges_views__JoinWith = ZeroInitialization::zero_init());std_ranges_views__JoinWith :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___class_std_basic_string_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_3 = <std_ranges_views__JoinWith >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , RvalueRef ::bind ( & mut ( * self__ ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {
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
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int__ > , pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {
    pub unsafe fn operator_call_2_class_std_vector_class_std_vector_int____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<CxxVector<i32>> >, ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_;
        let r_ = r_.as_ptr() as *mut CxxVector<CxxVector<i32>>;
        return {
            temporary!(__tmp_4: std_ranges_views__JoinWith = ZeroInitialization::zero_init());
            std_ranges_views__JoinWith :: operator_call_1_class_std_vector_class_std_vector_int____ref_const_int_ref ( LvalueRef::bind(& ( * (temporary!(__tmp_4 = <std_ranges_views__JoinWith >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 >  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .copy_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12___ > , pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { pub unsafe fn operator_call_2_class_std_ranges_single_view_int_ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_single_view_int_ >, ) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__  ; let r_ =  r_.as_ptr() as *mut std_ranges_single_view_int_  ; return { temporary!(__tmp_5: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_ranges_single_view_int__const_class__lambda_at_views_of_captures_cpp_31_12__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = <std_ranges_views__Transform >::default() ) ) ) ) , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12___
{
    __empty: EmptyObject,
}
pub unsafe fn operator_bitor_207(
    __return: *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__,
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >,
) {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__  ;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__  = self__ ;
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__Transform__class__lambda_at_views_of_captures_cpp_15_65___class_std_ranges_iota_view_int__int_ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
}
pub unsafe fn operator_bitor_208(
    __return: *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_>,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
    let self__ = self__.as_ptr()
        as *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_;
    std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}pub unsafe fn operator_bitor_209 ( r_: RvalueRef<std_ranges_iota_view_int__int_ >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__{
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__  ;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ :: operator_call_2_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind(&raw const ( * self__ ) ) , RvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_210(
    __return: *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___  = self__ ;
        std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__JoinWith__class_std_basic_string_char____class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
}pub unsafe fn operator_bitor_211 ( r_: LvalueRef<CxxVector<CxxVector<i32>> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ >, ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__{
    let r_ = r_.as_ptr() as *mut CxxVector<CxxVector<i32>>;
    let self__ = self__.as_ptr()
        as *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_;
    return std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_212(
    r_: RvalueRef<std_ranges_single_view_int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ >,
) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__
{
    let r_ = r_.as_ptr() as *mut std_ranges_single_view_int_;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__  ;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ :: operator_call_2_class_std_ranges_single_view_int_ ( LvalueRef::bind(&raw const ( * self__ ) ) , RvalueRef ::bind ( r_ ) , ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub unsafe fn operator_call_1_class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__,
        args_: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__::constructor_1_1(__return, 0 , RvalueRef::bind(args_ )) ;
        return;
    }    pub unsafe fn operator_call_1_class__lambda_at_views_of_captures_cpp_20_65_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class__lambda_at_views_of_captures_cpp_31_12__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__::constructor_1_1(&raw mut __v, 0 , LvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ {
    pub unsafe fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<libc::c_char>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_;
        let args_ = args_.as_ptr() as *mut libc::c_char;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        args_: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_;
        let args_ = args_.as_ptr() as *mut Vec<libc::c_char>;
        std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__return, 0 , RvalueRef::bind(args_ )) ;
        return;
    }
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_;
        let args_ = args_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { }
impl std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ { pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<CxxVector<i32>> >, ) { let t_ =  t_.as_ptr() as *mut CxxVector<CxxVector<i32>>  ; (&raw mut (*this)._M_r).write( t_   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ > , _M_r : *mut CxxVector<CxxVector<i32>> , }
impl std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ { pub unsafe fn begin ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<CxxVector<i32>> , ) { let this =  this.as_ptr() as *const std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  ; std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , __return , LvalueRef ::bind ( & mut ( * ( * this ) . _M_r ) ) , ) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<CxxVector<i32>> , ) { let this =  this.as_ptr() as *const std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  ; std_ranges___access__End :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , __return , LvalueRef ::bind ( & mut ( * ( * this ) . _M_r ) ) , ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , _M_r : Vec<libc::c_char> , }
impl std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_r).write(vec![0]);
    }
    pub unsafe fn constructor_2(this: *mut Self, t_: RvalueRef<Vec<libc::c_char>>) {
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this)._M_r).write(std::mem::replace(&mut (*t_), vec![0]));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        (&raw mut (*this)._M_r).write(std::mem::replace(&mut (*_a0)._M_r, vec![0]));
    }
    pub unsafe fn begin_9(
        this: LvalueRef<Self>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9))),
            __return,
            LvalueRef::bind(&mut (*this)._M_r),
        );
        return;
    }
    pub unsafe fn end_10(this: LvalueRef<Self>, __return: *mut RandomAccessIterator<libc::c_char>) {
        let this =  this.as_ptr() as *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10))),
            __return,
            LvalueRef::bind(&mut (*this)._M_r),
        );
        return;
    }
    pub unsafe fn begin_11(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_ranges___access__Begin::operator_call_2_const_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9))),
            __return,
            LvalueRef::bind(&(*this)._M_r),
        );
        return;
    }
    pub unsafe fn end_12(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_ranges___access__End::operator_call_2_const_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10))),
            __return,
            LvalueRef::bind(&(*this)._M_r),
        );
        return;
    }
}
pub static mut _S_has_simple_call_op_213: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__All {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_>,
    __empty: EmptyObject,
}
impl std_ranges_views__All {
    pub unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_basic_string_char_() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_vector_class_std_vector_int____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_single_view_int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            return *r_;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        {
            std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_5(__return, RvalueRef::bind(r_ )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__{
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
        {
            return (*r_).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        r_: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return, RvalueRef::bind(r_ )) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_vector_class_std_vector_int____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<CxxVector<i32>> >, ) -> std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____{
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut CxxVector<CxxVector<i32>>;
        {
            {
                return {
                    let mut __v: std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____  = ZeroInitialization::zero_init();
                    std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_single_view_int_>,
    ) -> std_ranges_single_view_int_ {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut std_ranges_single_view_int_;
        {
            return *r_;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut all_214: std::cell::LazyCell<std_ranges_views__All> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__All>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub __base : std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { __base : <std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base:
        std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this).__base).write(<std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this).__base).write(<std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} pub unsafe fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; return LvalueRef ::bind (  (std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} pub unsafe fn _M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false_ ( this: LvalueRef<Self> , i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ; std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
let mut f_ : FnPtr<Generic> = lambda! ( Generic , { } , | __return: *mut Vec<libc::c_char> , x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>, | { let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ; std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * x_ ) ) , __return , ) ;
return ;
;
} ) ;
;
;
std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false__ref ( LvalueRef::bind(&raw mut ( * this ) . __base . _M_payload ) , std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__ { _M_f : & mut f_ , } , LvalueRef ::bind ( i_ ) , ) ;
return LvalueRef ::bind (  (std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} pub unsafe fn _M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false_ ( this: LvalueRef<Self> , i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>, ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ; std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
let mut f_ : FnPtr<Generic> = lambda! ( Generic , { } , | __return: *mut Vec<libc::c_char> , x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>, | { let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ; std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * x_ ) ) , __return , ) ;
return ;
;
} ) ;
;
;
std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false__ref ( LvalueRef::bind(&raw mut ( * this ) . __base . _M_payload ) , std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2 { _M_f : & mut f_ , } , LvalueRef ::bind ( i_ ) , ) ;
return LvalueRef ::bind (  (std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let other_ =  other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; if   (  other_   ) != ( ( this ) .cast_const() )   { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub __base : std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { __base : <std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub __base : std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , }
impl std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { __base : <std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___non_propagating_cache_std_vector_int__std_allocator_int___ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_
{
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_
{
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
pub unsafe fn operator_eq_215(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_eq_199(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn operator_cmp_216(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_cmp_200(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn iter_move_217(
    __return: *mut Vec<libc::c_char>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
) {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ;
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ > , _M_current : std_ranges_iota_view_int__int___Iterator , _M_parent : *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , mut current_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ; { temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());  { let _f: *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)>  = & mut ( * ((std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_25 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun . __base ) , ) ).as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ; temporary!(__tmp_6 = std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_3 ( __return , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_6 ) , ) }   } ;
return ;
;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  ; std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = () ; type Reference = Vec<libc::c_char> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ >::default() ) , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : std::ptr::null_mut() , } } } }
pub unsafe fn operator_cmp_218(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_  ;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_cmp_200(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn iter_move_219(
    __return: *mut Vec<libc::c_char>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >>,
) {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_  ;
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ > , _M_current : std_ranges_iota_view_int__int___Iterator , _M_parent : *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , mut current_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_  ; { temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());  { let _f: *const FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)>  = & ( * ((std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_24 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun . __base ) , ) ).as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ; temporary!(__tmp_7 = std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_4 ( __return , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_7 ) , ) }   } ;
return ;
;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = () ; type Reference = Vec<libc::c_char> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ >::default() ) , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : std::ptr::null() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65___ > , _M_base : std_ranges_iota_view_int__int_ , _M_fun : std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_iota_view_int__int_ , mut fun_: FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> , ) { (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__::constructor_12_1(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_10 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__::constructor_2(&raw mut (*this)._M_fun, LvalueRef::bind(& ( * _a0 ) . _M_fun )) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut ( * _a0 ) . _M_fun )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_
{
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_
{
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
pub unsafe fn operator_eq_220(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_eq_199(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn operator_cmp_221(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_cmp_200(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn iter_move_222(
    __return: *mut Vec<libc::c_char>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
) {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ;
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ > , _M_current : std_ranges_iota_view_int__int___Iterator , _M_parent : *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , mut current_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ; { temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());  { let _f: *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)>  = & mut ( * ((std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ; temporary!(__tmp_8 = std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_5 ( __return , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_8 ) , ) }   } ;
return ;
;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  ; std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = () ; type Reference = Vec<libc::c_char> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ >::default() ) , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : std::ptr::null_mut() , } } } }
pub unsafe fn operator_cmp_223(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_  ;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_cmp_200(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn iter_move_224(
    __return: *mut Vec<libc::c_char>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >>,
) {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_  ;
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ > , _M_current : std_ranges_iota_view_int__int___Iterator , _M_parent : *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , mut current_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_  ; { temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());  { let _f: *const FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)>  = & ( * ((std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> ) ) ; temporary!(__tmp_9 = std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_6 ( __return , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_9 ) , ) }   } ;
return ;
;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = () ; type Reference = Vec<libc::c_char> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ >::default() ) , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : std::ptr::null() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65___ > , _M_base : std_ranges_iota_view_int__int_ , _M_fun : std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_iota_view_int__int_ , mut fun_: FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> , ) { (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_10 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ; return { let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) ;
__v } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_
{
    _M_end: *mut i32,
}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_ { _M_end : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_
{
    _M_end: *const i32,
}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_ { _M_end : std::ptr::null() , } } } }
pub unsafe fn operator_cmp_225(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_  ;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_current),
        &((*y_)._M_current),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ > , _M_current : *mut i32 , _M_parent : *mut std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ , }
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ , mut current_: *mut i32 , ) { (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_  ; return   { let _f: *mut FnPtr<fn(i32 ,) -> i32 >  = & mut ( * ((std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *mut i32  = & mut ( * ( * this ) . _M_current ) ; __invoke_7 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ >::default() ) , _M_current : std::ptr::null_mut() , _M_parent : std::ptr::null_mut() , } } } }
pub unsafe fn operator_cmp_226(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_  ;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_current),
        &((*y_)._M_current),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_ > , _M_current : *const i32 , _M_parent : *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ , }
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_  ; return   { let _f: *const FnPtr<fn(i32 ,) -> i32 >  = & ( * ((std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *const i32  = & ( * ( * this ) . _M_current ) ; __invoke_8 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_ >::default() ) , _M_current : std::ptr::null() , _M_parent : std::ptr::null() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12___ > , _M_base : std_ranges_single_view_int_ , _M_fun : std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ , }
impl
    std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__
{
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_base).write(<std_ranges_single_view_int_>::default());
        std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__::constructor_1(
            &raw mut (*this)._M_fun,
        );
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base_: std_ranges_single_view_int_,
        mut fun_: FnPtr<fn(i32) -> i32>,
    ) {
        (&raw mut (*this)._M_base).write(base_);
        std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__::constructor_3(
            &raw mut (*this)._M_fun,
            RvalueRef::bind(&mut fun_),
        );
    }    pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_{
        let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__  ;
        return {
            let mut __v: std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
            __v
        };
    }
}
pub static mut _S_arity_227: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_228: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Transform {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Transform {
    pub unsafe fn operator_call_1_class_std_ranges_iota_view_int__int__class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        f_: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        let f_ = f_.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_2(__return,   * r_   , ( * f_ ) .move_from() ) ;
        return;
    }    pub unsafe fn operator_call_1_class_std_ranges_iota_view_int__int__const_class__lambda_at_views_of_captures_cpp_20_65__ref ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_iota_view_int__int_ >, f_: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__{
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        let f_ = f_.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
        return {
            let mut __v: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::constructor_2(&raw mut __v,   * r_   , ( * f_ ) .copy_from() ) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class_std_ranges_single_view_int__const_class__lambda_at_views_of_captures_cpp_31_12__ref ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_single_view_int_ >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> i32 > >>, ) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__{
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ = r_.as_ptr() as *mut std_ranges_single_view_int_;
        let f_ = f_.as_ptr() as *const FnPtr<fn(i32) -> i32>;
        return {
            let mut __v: std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__::constructor_2(&raw mut __v,   * r_   , ( * f_ ) .copy_from() ) ;
            __v
        };
    }
}
pub static mut transform_229: std::cell::LazyCell<std_ranges_views__Transform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Transform>::default() });
pub unsafe fn __as_lvalue_230(t_: LvalueRef<CxxVector<i32>>) -> LvalueRef<CxxVector<i32>> {
    let t_ = t_.as_ptr() as *mut CxxVector<i32>;
    return LvalueRef::bind(t_);
}
pub static mut _S_arity_231: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_232: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) || ((false) && (true)) });
pub static mut _S_has_simple_extra_args_234: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || ((false) && (true)) });
pub static mut _S_has_simple_extra_args_236: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) || ((false) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__LazySplit {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_>,
    __empty: EmptyObject,
}
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ { pub unsafe fn constructor_3_1(this: *mut Self, r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, mut e_: libc::c_char , ) { let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ; std_ranges_views__All :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut all_214)) ) , &raw mut (*this)._M_base , RvalueRef ::bind ( r_ ) , ) ;
(&raw mut (*this)._M_outer_it).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false____0_ >::default() ); (&raw mut (*this).__pad0).write([0; 55]); (&raw mut (*this)._M_inner).write(<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this)._M_pattern).write(std_ranges_views__Single :: operator_call_1_char ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_201)) ) , RvalueRef ::bind ( & mut e_ ) , ) ); } }
static mut _S_ref_is_glvalue_238: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
static mut _S_ref_is_glvalue_240: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_false_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_true_
{
    __empty: EmptyObject,
}
static mut _S_ref_is_glvalue_241: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ { pub __base : EmptyBase< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_false_ > , _M_parent : *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ , _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , _M_inner_it : std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ { unsafe fn _M_get_outer_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; { return LvalueRef ::bind ( & mut ( * this ) . _M_outer_it ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_get_outer_2 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >> { let this =  this.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; { return LvalueRef ::bind ( & ( * this ) . _M_outer_it ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >, mut outer_: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , ) { let parent_ =  parent_.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__  ; (&raw mut (*this)._M_parent).write( parent_   ); (&raw mut (*this)._M_outer_it).write(outer_ ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this)._M_inner_it) ;
if { temporary!(__tmp_10: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ = ZeroInitialization::zero_init());! (   { let _x_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_   ; temporary!(__tmp_10 = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); operator_eq_215 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }   ) } { let inner_ : *mut Vec<libc::c_char> =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_update_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
{ temporary!(__tmp_11: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_11, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_11 , LvalueRef ::bind ( inner_ ) , ) ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_11 ) , ) }   } ;
std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
} } unsafe fn _M_update_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; let outer_ : *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_   ;
;
;
{ return LvalueRef ::bind (  (std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false_ ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_inner ) , LvalueRef ::bind ( outer_ ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_get_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; { return LvalueRef ::bind ( & mut ( * ((std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_8 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_inner ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_satisfy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; 'loop_: while true { if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { if   (   * ((get_182 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut *mut libc::c_char )   ) != ( std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_pattern ) , ) )   { break ;
} let inner_ : *mut Vec<libc::c_char> =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_update_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
{ temporary!(__tmp_12: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_12, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_12 , LvalueRef ::bind ( inner_ ) , ) ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_12 ) , ) }   } ;
} else { let inner_ : *mut Vec<libc::c_char> =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
if { temporary!(__tmp_13: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());NotEqualComparable::is_not_equal(( (get_183 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ).bind_lvalue_const(), (temporary!(__tmp_13, std_ranges___access__End :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_13 , LvalueRef ::bind ( inner_ ) , ) )).bind_lvalue_const()) } { break ;
} if { temporary!(__tmp_14: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ = ZeroInitialization::zero_init());  { let _x_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  = & ( * ((std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * ((std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ ) ) ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ ) ) ; temporary!(__tmp_14 = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); operator_eq_215 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) }   } { { } break ;
} { temporary!(__tmp_15: *mut libc::c_char = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_15 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_pattern ) , ) ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_0_char_ptr_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_15 ) , ) }   } ;
} } } unsafe fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); (&raw mut (*this)._M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >::default() ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this)._M_inner_it) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<libc::c_char > { let this =  this.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { return LvalueRef ::bind ( & mut ( * ( * ((get_188 ( LvalueRef ::bind ( & ( * this ) . _M_inner_it ) , ) ).as_ptr() as *const *mut libc::c_char ) ) ) ) ;
} else { return LvalueRef ::bind ( & mut ( * ((Indirection::indirection(( (get_189 ( LvalueRef ::bind ( & ( * this ) . _M_inner_it ) , ) ).as_ptr() as *const RandomAccessIterator<libc::c_char>   ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn operator_inc_12 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ; if   ( std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { ( * ((get_182 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut *mut libc::c_char ) ) .prefix_inc() ;
} else { PrefixIncrement::prefix_increment(( (get_183 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ).bind_lvalue()).as_ptr() ;
} std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut _S_ref_is_glvalue_242: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_true_ { pub __base : EmptyBase< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_true_ > , _M_parent : *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ , _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ , _M_inner_it : std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null() ); (&raw mut (*this)._M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >::default() ); std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this)._M_inner_it) ;
} }
pub unsafe fn operator_eq_243(
    x_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_  ;
    return {
        let _x_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_  =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_2 ( LvalueRef::bind(&raw const ( * x_ ) ) , ) ).as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_   ;
        operator_eq_215(LvalueRef::bind(_x_), LvalueRef::bind(&(*y_)._M_end))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >, ) { let parent_ =  parent_.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__  ; (&raw mut (*this)._M_end).write(std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * parent_ ) . _M_base ) , ) ); } pub unsafe fn constructor_2(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { pub unsafe fn constructor_2(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char___ > , pub _M_base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , _M_outer_it : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false____0_ , __pad0: [u8; 55], _M_inner : std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_pattern : std_ranges_single_view_char_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ { pub unsafe fn begin_6 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__  ; { let use_const_ : bool = ( false ) && ( false ) && ( false ) ;
;
;
return { let mut __v: std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__  ; let use_const_ : bool = ( false ) && ( false ) ;
;
;
{ return { let mut __v: std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_  = ZeroInitialization::zero_init(); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) )) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__  ; std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_4(&raw mut (*this)._M_base, LvalueRef::bind(& ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_outer_it).write(( * _a0 ) . _M_outer_it ); (&raw mut (*this).__pad0).write([0; 55]); std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut (*this)._M_inner, LvalueRef::bind(& ( * _a0 ) . _M_inner )) ;
(&raw mut (*this)._M_pattern).write(( * _a0 ) . _M_pattern ); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__  ; std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_outer_it).write(( * _a0 ) . _M_outer_it ); (&raw mut (*this).__pad0).write([0; 55]); std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(&raw mut (*this)._M_inner, RvalueRef::bind(& mut ( * _a0 ) . _M_inner )) ;
(&raw mut (*this)._M_pattern).write(( * _a0 ) . _M_pattern ); } }
static mut _S_ref_is_glvalue_244: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
static mut _S_ref_is_glvalue_245: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_false_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_true_
{
    __empty: EmptyObject,
}
static mut _S_ref_is_glvalue_246: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ { pub __base : EmptyBase< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_false_ > , _M_parent : *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , _M_inner_it : std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ { unsafe fn _M_get_outer_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; { return LvalueRef ::bind ( & mut ( * this ) . _M_outer_it ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_get_outer_2 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >> { let this =  this.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; { return LvalueRef ::bind ( & ( * this ) . _M_outer_it ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, mut outer_: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , ) { let parent_ =  parent_.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this)._M_parent).write( parent_   ); (&raw mut (*this)._M_outer_it).write(outer_ ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this)._M_inner_it) ;
if { temporary!(__tmp_16: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ = ZeroInitialization::zero_init());! (   { let _x_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_   ; temporary!(__tmp_16 = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); operator_eq_220 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & mut __tmp_16 ) , ) }   ) } { let inner_ : *mut Vec<libc::c_char> =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_update_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
{ temporary!(__tmp_17: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_17, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_17 , LvalueRef ::bind ( inner_ ) , ) ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_17 ) , ) }   } ;
std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
} } unsafe fn _M_update_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; let outer_ : *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_   ;
;
;
{ return LvalueRef ::bind (  (std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false_ ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_inner ) , LvalueRef ::bind ( outer_ ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_get_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; { return LvalueRef ::bind ( & mut ( * ((std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_8 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_inner ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_satisfy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; 'loop_: while true { if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { if { temporary!(__tmp_18: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());NotEqualComparable::is_not_equal(( (get_184 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ).bind_lvalue_const(), (temporary!(__tmp_18, std_ranges___access__End :: operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_18 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_pattern ) , ) )).bind_lvalue_const()) } { break ;
} let inner_ : *mut Vec<libc::c_char> =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_update_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
{ temporary!(__tmp_19: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_19, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_19 , LvalueRef ::bind ( inner_ ) , ) ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_19 ) , ) }   } ;
} else { let inner_ : *mut Vec<libc::c_char> =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ;
;
;
if { temporary!(__tmp_20: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());NotEqualComparable::is_not_equal(( (get_185 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ).bind_lvalue_const(), (temporary!(__tmp_20, std_ranges___access__End :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_20 , LvalueRef ::bind ( inner_ ) , ) )).bind_lvalue_const()) } { break ;
} if { temporary!(__tmp_21: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ = ZeroInitialization::zero_init());  { let _x_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  = & ( * ((std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * ((std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ ) ) ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ ) ) ; temporary!(__tmp_21 = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); operator_eq_220 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & mut __tmp_21 ) , ) }   } { { } break ;
} { temporary!(__tmp_22: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_22, std_ranges___access__Begin :: operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_22 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_pattern ) , ) ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_22 ) , ) }   } ;
} } } unsafe fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); (&raw mut (*this)._M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >::default() ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this)._M_inner_it) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<libc::c_char > { let this =  this.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { return LvalueRef ::bind ( & mut ( * ((Indirection::indirection(( (get_190 ( LvalueRef ::bind ( & ( * this ) . _M_inner_it ) , ) ).as_ptr() as *const RandomAccessIterator<libc::c_char>   ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} else { return LvalueRef ::bind ( & mut ( * ((Indirection::indirection(( (get_191 ( LvalueRef ::bind ( & ( * this ) . _M_inner_it ) , ) ).as_ptr() as *const RandomAccessIterator<libc::c_char>   ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn operator_inc_12 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ; if   ( std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { PrefixIncrement::prefix_increment(( (get_184 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ).bind_lvalue()).as_ptr() ;
} else { PrefixIncrement::prefix_increment(( (get_185 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char>   ).bind_lvalue()).as_ptr() ;
} std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut _S_ref_is_glvalue_247: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_true_ { pub __base : EmptyBase< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_true_ > , _M_parent : *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ , _M_inner_it : std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null() ); (&raw mut (*this)._M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >::default() ); std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(&raw mut (*this)._M_inner_it) ;
} }
pub unsafe fn operator_eq_248(
    x_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_  ;
    return {
        let _x_: *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_  =  (std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_2 ( LvalueRef::bind(&raw const ( * x_ ) ) , ) ).as_ptr() as *const std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_   ;
        operator_eq_220(LvalueRef::bind(_x_), LvalueRef::bind(&(*y_)._M_end))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let parent_ =  parent_.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this)._M_end).write(std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * parent_ ) . _M_base ) , ) ); } pub unsafe fn constructor_2(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { pub unsafe fn constructor_2(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > , pub _M_base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , _M_outer_it : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false____0_ , __pad0: [u8; 23], _M_inner : std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_pattern : std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , pattern_: ParameterObject<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let pattern_ =  pattern_.as_ptr() as *mut std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ; (&raw mut (*this)._M_base).write(base_ .clone() ); (&raw mut (*this)._M_outer_it).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false____0_ >::default() ); (&raw mut (*this).__pad0).write([0; 23]); (&raw mut (*this)._M_inner).write(<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(&raw mut (*this)._M_pattern, RvalueRef::bind(pattern_ )) ;
} pub unsafe fn begin_6 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; { let use_const_ : bool = ( false ) && ( false ) && ( false ) ;
;
;
return { let mut __v: std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let use_const_ : bool = ( false ) && ( false ) ;
;
;
{ return { let mut __v: std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_  = ZeroInitialization::zero_init(); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) )) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base .clone() ); (&raw mut (*this)._M_outer_it).write(( * _a0 ) . _M_outer_it ); (&raw mut (*this).__pad0).write([0; 23]); std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(&raw mut (*this)._M_inner, RvalueRef::bind(& mut ( * _a0 ) . _M_inner )) ;
std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(&raw mut (*this)._M_pattern, RvalueRef::bind(& mut ( * _a0 ) . _M_pattern )) ;
} }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ { pub unsafe fn constructor_3_1(this: *mut Self, r_: LvalueRef<CxxVector<CxxVector<i32>> >, mut e_: i32 , ) { let r_ =  r_.as_ptr() as *mut CxxVector<CxxVector<i32>>  ; (&raw mut (*this)._M_base).write(std_ranges_views__All :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut all_214)) ) , LvalueRef ::bind ( r_ ) , ) ); (&raw mut (*this)._M_outer_it).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int________0_ >::default() ); (&raw mut (*this).__pad0).write([0; 7]); (&raw mut (*this)._M_inner).write(<std_ranges___detail___non_propagating_cache_std_vector_int__std_allocator_int___ref_ >::default() ); (&raw mut (*this)._M_pattern).write(std_ranges_views__Single :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_201)) ) , RvalueRef ::bind ( & mut e_ ) , ) ); } }
static mut _S_ref_is_glvalue_249: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
static mut _S_ref_is_glvalue_251: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
;
;
;
;
;
;
;
;
;
;
{ { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
;
;
;
;
;
;
;
;
;
;
{ { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } }
static mut _S_ref_is_glvalue_252: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn operator_eq_253(
    x_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ;
    return (Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_outer_it).bind_lvalue_const(),
        (&(*y_)._M_outer_it).bind_lvalue_const(),
    )) && ({
        let _a: *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & ( * x_ ) . _M_inner_it ;
        let _b: *const std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & ( * y_ ) . _M_inner_it ;
        operator_eq_196(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { pub __base : EmptyBase< std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_ > , _M_parent : *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ , _M_outer_it : RandomAccessIterator<CxxVector<i32>> , _M_inner_it : std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { unsafe fn _M_get_outer_1 ( this: LvalueRef<Self> , ) -> LvalueRef<RandomAccessIterator<CxxVector<i32>> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ; { return LvalueRef ::bind ( & mut ( * this ) . _M_outer_it ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ >, outer_: ParameterObject<RandomAccessIterator<CxxVector<i32>> >, ) { let outer_ =  outer_.as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>  ; let parent_ =  parent_.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__  ; (&raw mut (*this)._M_parent).write( parent_   ); Constructor::construct( &raw mut (*this)._M_outer_it , ((outer_ ).bind_rvalue(),)) ;
std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(&raw mut (*this)._M_inner_it) ;
if { temporary!(__tmp_23: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());NotEqualComparable::is_not_equal(( (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>   ).bind_lvalue_const(), (temporary!(__tmp_23, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_23 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) )).bind_lvalue_const()) } { let inner_ : *mut CxxVector<i32> =  (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_update_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut CxxVector<i32>   ;
;
;
{ temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_24, std_ranges___access__Begin :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_24 , LvalueRef ::bind ( inner_ ) , ) ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_24 ) , ) }   } ;
std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
} } unsafe fn _M_update_inner ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ; let outer_ : *mut RandomAccessIterator<CxxVector<i32>> =  (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>   ;
;
;
{ return LvalueRef ::bind (  (__as_lvalue_230 ( LvalueRef ::bind ( & mut ( * ((Indirection::indirection((outer_ ).bind_lvalue_const())).as_ptr() as *mut CxxVector<i32> ) ) ) , ) ).as_ptr() as *mut CxxVector<i32>   ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_get_inner ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32> > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ; { return LvalueRef ::bind (  (__as_lvalue_230 ( LvalueRef ::bind ( & mut ( * ((Indirection::indirection(( (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>   ).bind_lvalue_const())).as_ptr() as *mut CxxVector<i32> ) ) ) , ) ).as_ptr() as *mut CxxVector<i32>   ) ;
} panic!("ub: non-void function does not return a value") } unsafe fn _M_satisfy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ; 'loop_: while true { if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { if   (   * ((get_186 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut *mut i32 )   ) != ( std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_pattern ) , ) )   { break ;
} let inner_ : *mut CxxVector<i32> =  (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_update_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut CxxVector<i32>   ;
;
;
{ temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_25, std_ranges___access__Begin :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_25 , LvalueRef ::bind ( inner_ ) , ) ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_25 ) , ) }   } ;
} else { let inner_ : *mut CxxVector<i32> =  (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_inner ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut CxxVector<i32>   ;
;
;
if { temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());NotEqualComparable::is_not_equal(( (get_187 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<i32>   ).bind_lvalue_const(), (temporary!(__tmp_26, std_ranges___access__End :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_26 , LvalueRef ::bind ( inner_ ) , ) )).bind_lvalue_const()) } { break ;
} if { temporary!(__tmp_27: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());Cpp17EqualityComparable::is_equal((PrefixIncrement::prefix_increment(( (std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut RandomAccessIterator<CxxVector<i32>>   ).bind_lvalue()).as_ptr() ).bind_lvalue_const(), (temporary!(__tmp_27, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_27 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) )).bind_lvalue_const()) } { { std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_0_0 ( LvalueRef::bind(&raw mut ( * this ) . _M_inner_it ) , ) ;
} break ;
} { temporary!(__tmp_28: *mut i32 = ZeroInitialization::zero_init());  { let __object = &raw mut ( * this ) . _M_inner_it ; temporary!(__tmp_28 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_pattern ) , ) ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_0_int_ptr_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_28 ) , ) }   } ;
} } } unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); (&raw mut (*this)._M_outer_it).write(RandomAccessIterator::default() ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(&raw mut (*this)._M_inner_it) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *const std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ; if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { return LvalueRef ::bind ( & mut ( * ( * ((get_192 ( LvalueRef ::bind ( & ( * this ) . _M_inner_it ) , ) ).as_ptr() as *const *mut i32 ) ) ) ) ;
} else { return LvalueRef ::bind ( & mut ( * ((Indirection::indirection(( (get_193 ( LvalueRef ::bind ( & ( * this ) . _M_inner_it ) , ) ).as_ptr() as *const RandomAccessIterator<i32>   ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn operator_inc_12 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  ; if   ( std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(&raw const ( * this ) . _M_inner_it ) , ) ) == ( 0_usize )   { ( * ((get_186 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut *mut i32 ) ) .prefix_inc() ;
} else { PrefixIncrement::prefix_increment(( (get_187 ( LvalueRef ::bind ( & mut ( * this ) . _M_inner_it ) , ) ).as_ptr() as *mut RandomAccessIterator<i32>   ).bind_lvalue()).as_ptr() ;
} std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_satisfy ( LvalueRef::bind(this ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
static mut _S_ref_is_glvalue_254: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_true_ { pub __base : EmptyBase< std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_ > , _M_parent : *const std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ , _M_outer_it : RandomAccessIterator<CxxVector<i32>> , _M_inner_it : std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_3(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null() ); (&raw mut (*this)._M_outer_it).write(RandomAccessIterator::default() ); std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(&raw mut (*this)._M_inner_it) ;
} }
impl IteratorTraits for std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int___ > , pub _M_base : std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ , _M_outer_it : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int________0_ , __pad0: [u8; 7], _M_inner : std_ranges___detail___non_propagating_cache_std_vector_int__std_allocator_int___ref_ , _M_pattern : std_ranges_single_view_int_ , }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ { pub unsafe fn begin_6 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__  ; { let use_const_ : bool = ( true ) && ( true ) && ( false ) ;
;
;
{ temporary!(__tmp_29: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), ParameterObject::bind(temporary!(__tmp_29, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_9)) ) , &raw mut __tmp_29 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__  ; let use_const_ : bool = ( true ) && ( false ) ;
;
;
{ { temporary!(__tmp_30: RandomAccessIterator<CxxVector<i32>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), ParameterObject::bind(temporary!(__tmp_30, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_10)) ) , &raw mut __tmp_30 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } }
pub static mut _S_arity_255: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_256: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut _S_has_simple_extra_args_257: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_has_simple_extra_args_258: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__JoinWith {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_>,
    __empty: EmptyObject,
}
impl std_ranges_views__JoinWith {
    pub unsafe fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___const_char_ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
        f_: LvalueRef<Const<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__JoinWith;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__  ;
        let f_ = f_.as_ptr() as *const libc::c_char;
        std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__::constructor_3_1(__return, RvalueRef::bind(r_ ),   * f_   ) ;
        return;
    }
    pub unsafe fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >,
        f_: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__JoinWith;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__  ;
        let f_ = f_.as_ptr() as *mut Vec<libc::c_char>;
        {
            temporary!(__tmp_31: std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
            std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__return, ( * r_ ) .clone() , ParameterObject::bind(temporary!(__tmp_31, std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(&raw mut __tmp_31, RvalueRef::bind(f_ )) )) )
        };
        return;
    }    pub unsafe fn operator_call_1_class_std_vector_class_std_vector_int____ref_const_int_ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<CxxVector<i32>> >, f_: LvalueRef<Const<i32 >>, ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__{
        let this = this.as_ptr() as *const std_ranges_views__JoinWith;
        let r_ = r_.as_ptr() as *mut CxxVector<CxxVector<i32>>;
        let f_ = f_.as_ptr() as *const i32;
        return {
            let mut __v: std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__  = ZeroInitialization::zero_init();
            std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__::constructor_3_1(&raw mut __v, LvalueRef::bind(r_ ),   * f_   ) ;
            __v
        };
    }
}
pub static mut join_with_259: std::cell::LazyCell<std_ranges_views__JoinWith> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__JoinWith>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"x".as_ptr(),
        (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut k: i32 = 2;
    {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_34: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ = ZeroInitialization::zero_init());
        temporary!(__tmp_41: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_40: std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ = temporary!(__tmp_32,   { temporary!(__tmp_33,   { temporary!(__tmp_34 =   { temporary!(__tmp_35 = 1 ); temporary!(__tmp_36 = 4 ); std_ranges_views__Iota :: operator_call_2_int_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_202)) ) , RvalueRef ::bind ( & mut __tmp_35 ) , RvalueRef ::bind ( & mut __tmp_36 ) , ) }   ); temporary!(__tmp_37,   { let __object = &raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_229)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ; temporary!(__tmp_38 = lambda! ( { let s : Vec<libc::c_char> = (s ).clone() ;
let k : i32 = k ;
} , | __return: *mut Vec<libc::c_char> , mut i : i32 , | { __return .write ( { temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s =  (s ).clone() ; __s.append_chars(( *temporary!(__tmp_39 = i32::format_into(   ( i ) * ( k )    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() )   ).chars()); __s} } ) ;
return ;
;
} ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(__object) , &raw mut __tmp_37 , RvalueRef ::bind ( & mut __tmp_38 ) , ) }   ); operator_bitor_207 ( &raw mut __tmp_33 , RvalueRef ::bind ( & mut __tmp_34 ) , RvalueRef ::bind ( & mut __tmp_37 ) , ) }   ); temporary!(__tmp_40 =   { temporary!(__tmp_41 =   ',' as libc::c_char   ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ :: operator_call_1_char ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut join_with_259)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ >()) ) , RvalueRef ::bind ( & mut __tmp_41 ) , ) }   ); operator_bitor_208 ( &raw mut __tmp_32 , RvalueRef ::bind ( & mut __tmp_33 ) , RvalueRef ::bind ( & mut __tmp_40 ) , ) }   ) ;
        let mut __begin1 : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ = std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__::begin_6 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ = std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__::end_8 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_  = & __begin1 ;
            operator_eq_243(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut ch : libc::c_char =   * ((std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut libc::c_char )   ;
                libc::printf(c"%c".as_ptr() as *const libc::c_char, ch as i32);
            }
            std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ :: operator_inc_12 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_44: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: FnPtr<fn(*mut Vec<libc::c_char> ,i32 ,)> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ = ZeroInitialization::zero_init());
        temporary!(__tmp_43: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ = ZeroInitialization::zero_init());
        temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ = temporary!(__tmp_42,   { temporary!(__tmp_43 =   { temporary!(__tmp_44 =   { temporary!(__tmp_45 = 1 ); temporary!(__tmp_46 = 4 ); std_ranges_views__Iota :: operator_call_2_int_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_202)) ) , RvalueRef ::bind ( & mut __tmp_45 ) , RvalueRef ::bind ( & mut __tmp_46 ) , ) }   ); temporary!(__tmp_47 =   { let __object = &raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_229)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ; temporary!(__tmp_48 = lambda! ( { let s : *mut Vec<libc::c_char> = & mut s ;
let k : *mut i32 = & mut k ;
} , | __return: *mut Vec<libc::c_char> , mut i : i32 , | { __return .write ( { temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s =  (  * s   ).clone() ; __s.append_chars(( *temporary!(__tmp_49 = i32::format_into(   ( i ) * (   * k   )    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() )   ).chars()); __s} } ) ;
return ;
;
} ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_views_of_captures_cpp_20_65_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_48 ) , ) }   ); operator_bitor_209 ( RvalueRef ::bind ( & mut __tmp_44 ) , RvalueRef ::bind ( & mut __tmp_47 ) , ) }   ); temporary!(__tmp_50,   { temporary!(__tmp_51 = std::slice::from_raw_parts( c"--" .as_ptr()  , (0..).take_while(|&i| *(c"--" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut join_with_259)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ >()) ) , &raw mut __tmp_50 , RvalueRef ::bind ( & mut __tmp_51 ) , ) }   ); operator_bitor_210 ( &raw mut __tmp_42 , RvalueRef ::bind ( & mut __tmp_43 ) , RvalueRef ::bind ( & mut __tmp_50 ) , ) }   ) ;
        let mut __begin1 : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ = std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_6 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ = std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_8 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_  = & __begin1 ;
            operator_eq_248(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut ch : libc::c_char =   * ((std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut libc::c_char )   ;
                libc::printf(c"%c".as_ptr() as *const libc::c_char, ch as i32);
            }
            std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ :: operator_inc_12 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(v, CxxVector<CxxVector<i32>>, |v| {
        temporary!(__tmp_52: [ CxxVector<i32> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_52, {
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_52)[0],
                        (
                            (&mut (CxxInitializerList::new(&mut ([1, 2]) as *const i32, 2)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_52)[1],
                        (
                            (&mut (CxxInitializerList::new(&mut ([3]) as *const i32, 1)))
                                .bind_parameter_object(),
                        ),
                    );
                    Constructor::construct(&raw mut (*&raw mut __tmp_52)[2], ());
                }) as *const CxxVector<i32>,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_55: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_54: std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_53: std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ = temporary!(__tmp_53 =   { let _r_: *mut CxxVector<CxxVector<i32>>  = & mut v ; temporary!(__tmp_54 =   { temporary!(__tmp_55 = 0 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut join_with_259)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ >()) ) , RvalueRef ::bind ( & mut __tmp_55 ) , ) }   ); operator_bitor_211 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_54 ) , ) }   ) ;
        let mut __begin1 : std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ = std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__::begin_6 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ = std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__::end_8 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_  = & __begin1 ;
            operator_eq_253(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 =   * ((std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut i32 )   ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
            }
            std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ :: operator_inc_12 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    {
        temporary!(__tmp_57: (Vec<libc::c_char>, i32) = ZeroInitialization::zero_init());
        temporary!(__tmp_56: std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = temporary!(__tmp_56,   { temporary!(__tmp_57 = ( (s ).clone() ,  3  ) ); std_ranges_views__Single :: operator_call_1_struct_std_pair_class_std_basic_string_char___int_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_201)) ) , &raw mut __tmp_56 , RvalueRef ::bind ( & mut __tmp_57 ) , ) }   ) ;
        let mut __begin1 : *mut (Vec<libc::c_char>, i32) = std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::begin_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : *mut (Vec<libc::c_char>, i32) = std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::end_7 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut (Vec<libc::c_char>, i32) = &mut (*__begin1);
            libc::printf(
                c"%s%d\n".as_ptr() as *const libc::c_char,
                ((*p).0).as_ptr(),
                (*p).1,
            );
        }
    }
    let mut f: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
        unsafe {
            return (i) + (1);
        }
    });
    let mut t : std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ = { temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());temporary!(__tmp_58: std_ranges_single_view_int_ = ZeroInitialization::zero_init());temporary!(__tmp_60: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ = ZeroInitialization::zero_init());  { temporary!(__tmp_58 =   { temporary!(__tmp_59 = 7 ); std_ranges_views__Single :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_201)) ) , RvalueRef ::bind ( & mut __tmp_59 ) , ) }   ); temporary!(__tmp_60 = std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_views_of_captures_cpp_31_12__ref ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_229)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ) , LvalueRef ::bind ( & mut f ) , ) ); operator_bitor_212 ( RvalueRef ::bind ( & mut __tmp_58 ) , RvalueRef ::bind ( & mut __tmp_60 ) , ) }   } ;
    {
        temporary!(__tmp_61: std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_61 = std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__::begin_5 ( LvalueRef::bind(&raw mut t ) , ) ) ) ) ) , )   , )
    };
    0
}
pub unsafe fn raw_address_260(
    object: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_261(
    object: LvalueRef<RandomAccessIterator<libc::c_char>>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_262(object: LvalueRef<*mut libc::c_char>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut *mut libc::c_char;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_263(object: LvalueRef<RandomAccessIterator<i32>>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut RandomAccessIterator<i32>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_264(object: LvalueRef<*mut i32>) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut *mut i32;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_265(
    object: LvalueRef<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> *mut ::libc::c_void {
    let object =  object.as_ptr() as *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_266(
    object: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> *mut ::libc::c_void {
    let object =  object.as_ptr() as *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_267(
    object: LvalueRef<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> *mut ::libc::c_void {
    let object =  object.as_ptr() as *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_268(
    object: LvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
) -> *mut ::libc::c_void {
    let object = object.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn construct_at_19(
    mut location: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>,
    args: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
) -> *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> {
    let args = args.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    {
        return {
            let __p: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> =
                (raw_address_260(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).move_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_21(
    mut location: *mut RandomAccessIterator<libc::c_char>,
    args: RvalueRef<RandomAccessIterator<libc::c_char>>,
) -> *mut RandomAccessIterator<libc::c_char> {
    let args = args.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        return {
            let __p: *mut RandomAccessIterator<libc::c_char> =
                (raw_address_261(LvalueRef::bind(&mut (*location)))).cast();
            Constructor::construct(__p, ((args).bind_rvalue(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_23(
    mut location: *mut *mut libc::c_char,
    args: RvalueRef<*mut libc::c_char>,
) -> *mut *mut libc::c_char {
    let args = args.as_ptr() as *mut *mut libc::c_char;
    {
        return {
            let __p: *mut *mut libc::c_char =
                (raw_address_262(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_25(
    mut location: *mut RandomAccessIterator<i32>,
    args: RvalueRef<RandomAccessIterator<i32>>,
) -> *mut RandomAccessIterator<i32> {
    let args = args.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        return {
            let __p: *mut RandomAccessIterator<i32> =
                (raw_address_263(LvalueRef::bind(&mut (*location)))).cast();
            Constructor::construct(__p, ((args).bind_rvalue(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_27(mut location: *mut *mut i32) -> *mut *mut i32 {
    {
        return {
            let __p: *mut *mut i32 = (raw_address_264(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(std::ptr::null_mut());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_29(
    mut location: *mut *mut i32,
    args: RvalueRef<*mut i32>,
) -> *mut *mut i32 {
    let args = args.as_ptr() as *mut *mut i32;
    {
        return {
            let __p: *mut *mut i32 = (raw_address_264(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write(*args);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_269 ( mut location : *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<RandomAccessIterator<libc::c_char> >, ) -> *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = (raw_address_265 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_3(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_270 ( mut location : *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<*mut libc::c_char >, ) -> *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_0_;
    let args_2 = args_2.as_ptr() as *mut *mut libc::c_char;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = (raw_address_265 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_2(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_271 ( mut location : *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<RandomAccessIterator<libc::c_char> >, ) -> *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = (raw_address_266 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_3(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_272 ( mut location : *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<RandomAccessIterator<libc::c_char> >, ) -> *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_0_;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = (raw_address_266 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_2(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_273 ( mut location : *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<RandomAccessIterator<i32> >, ) -> *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_1_;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = (raw_address_267 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_3(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_274 ( mut location : *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , args: LvalueRef<Const<std_in_place_index_t_0_ >>, ) -> *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
    let args = args.as_ptr() as *const std_in_place_index_t_0_;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = (raw_address_267 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(__p,   * args   ) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn construct_at_275 ( mut location : *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<*mut i32 >, ) -> *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
    let args_1 = args_1.as_ptr() as *const std_in_place_index_t_0_;
    let args_2 = args_2.as_ptr() as *mut *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = (raw_address_267 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_2(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_31(
    mut location: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>,
    args: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
) -> *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> {
    let args = args.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    {
        return {
            let __p: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> =
                (raw_address_260(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).copy_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_198(
    mut location: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>,
    args: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>,
) -> *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> {
    let args = args.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    {
        return {
            let __p: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> =
                (raw_address_268(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).move_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_197(
    mut location: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)>,
    args: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char>, i32)>>>,
) -> *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> {
    let args = args.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char>, i32)>;
    {
        return {
            let __p: *mut FnPtr<fn(*mut Vec<libc::c_char>, i32)> =
                (raw_address_268(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).copy_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl CopyAssignable for std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______::move_assign is never defined") } }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__::move_assign is never defined") } }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_0);
    std::cell::LazyCell::force(&*&raw const in_place_index_1);
    std::cell::LazyCell::force(&*&raw const in_place_index_2);
    std::cell::LazyCell::force(&*&raw const begin_9);
    std::cell::LazyCell::force(&*&raw const end_10);
    std::cell::LazyCell::force(&*&raw const size_11);
    std::cell::LazyCell::force(&*&raw const empty_12);
    std::cell::LazyCell::force(&*&raw const data_13);
    std::cell::LazyCell::force(&*&raw const cbegin_14);
    std::cell::LazyCell::force(&*&raw const cend_15);
    std::cell::LazyCell::force(&*&raw const advance_16);
    std::cell::LazyCell::force(&*&raw const prev_17);
    std::cell::LazyCell::force(&*&raw const trivial__34);
    std::cell::LazyCell::force(&*&raw const cpp2rust_is_trivial_optional_35);
    std::cell::LazyCell::force(&*&raw const variant_npos_41);
    std::cell::LazyCell::force(&*&raw const __trivial_42);
    std::cell::LazyCell::force(&*&raw const __copies_45);
    std::cell::LazyCell::force(&*&raw const __moves_48);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_51);
    std::cell::LazyCell::force(&*&raw const __move_assigns_54);
    std::cell::LazyCell::force(&*&raw const __trivial_59);
    std::cell::LazyCell::force(&*&raw const __copies_60);
    std::cell::LazyCell::force(&*&raw const __moves_61);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_62);
    std::cell::LazyCell::force(&*&raw const __move_assigns_63);
    std::cell::LazyCell::force(&*&raw const __trivial_66);
    std::cell::LazyCell::force(&*&raw const __copies_69);
    std::cell::LazyCell::force(&*&raw const __moves_72);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_75);
    std::cell::LazyCell::force(&*&raw const __move_assigns_78);
    std::cell::LazyCell::force(&*&raw const __trivial_83);
    std::cell::LazyCell::force(&*&raw const __copies_85);
    std::cell::LazyCell::force(&*&raw const __moves_87);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_89);
    std::cell::LazyCell::force(&*&raw const __move_assigns_91);
    std::cell::LazyCell::force(&*&raw const __trivial_93);
    std::cell::LazyCell::force(&*&raw const __copies_95);
    std::cell::LazyCell::force(&*&raw const __moves_97);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_99);
    std::cell::LazyCell::force(&*&raw const __move_assigns_101);
    std::cell::LazyCell::force(&*&raw const __trivial_103);
    std::cell::LazyCell::force(&*&raw const __copies_105);
    std::cell::LazyCell::force(&*&raw const __moves_107);
    std::cell::LazyCell::force(&*&raw const __copy_assigns_109);
    std::cell::LazyCell::force(&*&raw const __move_assigns_111);
    std::cell::LazyCell::force(&*&raw const variant_size_v_113);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_115);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_117);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_118);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_moves_into_variant_119);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_120);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_124);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_128);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_129);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_made_first_133);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_44);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_43);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_68);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_67);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_84);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_94);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_is_trivial_alternative_104);
    std::cell::LazyCell::force(&*&raw const single_201);
    std::cell::LazyCell::force(&*&raw const iota_202);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_213);
    std::cell::LazyCell::force(&*&raw const all_214);
    std::cell::LazyCell::force(&*&raw const _S_arity_227);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_228);
    std::cell::LazyCell::force(&*&raw const transform_229);
    std::cell::LazyCell::force(&*&raw const _S_arity_231);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_232);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_234);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_236);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_238);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_240);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_241);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_242);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_244);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_245);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_246);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_247);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_249);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_251);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_252);
    std::cell::LazyCell::force(&*&raw const _S_ref_is_glvalue_254);
    std::cell::LazyCell::force(&*&raw const _S_arity_255);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_256);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_257);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_258);
    std::cell::LazyCell::force(&*&raw const join_with_259);
}
