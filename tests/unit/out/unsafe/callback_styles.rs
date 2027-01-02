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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_less {
    __empty: EmptyObject,
}
impl std_ranges_less {
    pub unsafe fn operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        u_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_less;
        let t_ = t_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let u_ = u_.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            return libcc2rs::is_lt({
                let _a: std_basic_string_view_char__std_char_traits_char__ = *t_;
                let _b: std_basic_string_view_char__std_char_traits_char__ = *u_;
                operator_cmp_0(_a, _b)
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<u64>,
        u_: RvalueRef<u64>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_less;
        let t_ = t_.as_ptr() as *mut u64;
        let u_ = u_.as_ptr() as *mut u64;
        {
            return (*t_) < (*u_);
        }
        panic!("ub: non-void function does not return a value")
    }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__false__ {
    base_: std___cpp2rust_deque_iterator_const_char_ptr__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__false__ {
    type DifferenceType = i64;
    type ValueType = *const libc::c_char;
    type Pointer = *mut *const libc::c_char;
    type Reference = LvalueRef<*const libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__true__ {
    base_: std___cpp2rust_deque_iterator_const_char_ptr__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__true__ {
    type DifferenceType = i64;
    type ValueType = *const libc::c_char;
    type Pointer = *const *const libc::c_char;
    type Reference = LvalueRef<Const<*const libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false__ { type DifferenceType = i64 ; type ValueType = (Vec<libc::c_char>, std_function_int__int__) ; type Pointer = *mut (Vec<libc::c_char>, std_function_int__int__) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_function_int__int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true__ { type DifferenceType = i64 ; type ValueType = (Vec<libc::c_char>, std_function_int__int__) ; type Pointer = *const (Vec<libc::c_char>, std_function_int__int__) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_vector_class_std_unique_ptr_struct_Person____ref() -> bool {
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        t_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<std_unique_ptr_Person__std_default_delete_Person__>;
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
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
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
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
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
    unsafe fn _S_noexcept_1_class_std_vector_class_std_unique_ptr_struct_Person____ref() -> bool {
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        t_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<std_unique_ptr_Person__std_default_delete_Person__>;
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
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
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
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ;
        {
            {
                std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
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
pub static mut begin_1: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_2: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_3: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_4: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_5: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
impl std_ranges___advance_fn {
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        bound_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
    ) {
        let bound_ = bound_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let this = this.as_ptr() as *const std_ranges___advance_fn;
        let it_ = it_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        {
            MoveAssignable::move_assign((it_).bind_lvalue(), (bound_).bind_rvalue()).as_ptr();
        }
    }
}
pub static mut advance_6: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___next_fn {
    __empty: EmptyObject,
}
impl std_ranges___next_fn {
    pub unsafe fn operator_call_3_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        x_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        bound_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
    ) {
        let x_ = x_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let bound_ = bound_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let this = this.as_ptr() as *const std_ranges___next_fn;
        {
            temporary!(__tmp_0: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0,
                    Constructor::construct(&raw mut __tmp_0, ((bound_).bind_lvalue_const(),))
                );
                std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_6)) ) , LvalueRef ::bind ( x_ ) , ParameterObject::bind(& mut __tmp_0) , )
            }
        };
        Constructor::construct(__return, ((x_).bind_rvalue(),));
        return;
    }
}
pub static mut next_7: std::cell::LazyCell<std_ranges___next_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___next_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_8: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __invoke_9(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
    >,
    args: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
) -> i32 {
    let f = f.as_ptr()
        as *mut FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >;
    let args = args.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
    {
        return (*f).call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: LvalueRef<std_greater_void_>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> bool {
    let f = f.as_ptr() as *mut std_greater_void_;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _a: *mut i32 = args_1;
            let _b: *mut i32 = args_2;
            std_greater_void_::operator_call_1_int_int(
                LvalueRef::bind(&raw const (*f)),
                RvalueRef::bind(_a),
                RvalueRef::bind(_b),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
            ) -> std_basic_string_view_char__std_char_traits_char__>(0)
            .call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(
    f: LvalueRef<std_ranges_less>,
    args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    args_2: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) -> bool {
    let f = f.as_ptr() as *mut std_ranges_less;
    let args_1 = args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    {
        return {
            let _t_: *mut std_basic_string_view_char__std_char_traits_char__ = args_1;
            let _u_: *mut std_basic_string_view_char__std_char_traits_char__ = args_2;
            std_ranges_less :: operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_ ( LvalueRef::bind(&raw const ( * f ) ) , RvalueRef ::bind ( _t_ ) , RvalueRef ::bind ( _u_ ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(
    f: LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f =
        f.as_ptr() as *mut FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return (*f).call(basic_string_convert_14(LvalueRef::bind(args))) as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: LvalueRef<std_ranges_less>,
    args_1: RvalueRef<u64>,
    args_2: RvalueRef<u64>,
) -> bool {
    let f = f.as_ptr() as *mut std_ranges_less;
    let args_1 = args_1.as_ptr() as *mut u64;
    let args_2 = args_2.as_ptr() as *mut u64;
    {
        return {
            let _t_: *mut u64 = args_1;
            let _u_: *mut u64 = args_2;
            std_ranges_less::operator_call_1_unsigned_long_unsigned_long(
                LvalueRef::bind(&raw const (*f)),
                RvalueRef::bind(_t_),
                RvalueRef::bind(_u_),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_16(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
    >,
    args: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
) -> i32 {
    let f = f.as_ptr()
        as *mut FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >;
    let args = args.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
    {
        return (*f).call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_17(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args = args.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
            ) -> std_basic_string_view_char__std_char_traits_char__>(0)
            .call(LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_18(
    f: LvalueRef<Const<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>>,
    args: LvalueRef<Vec<libc::c_char>>,
) -> u64 {
    let f =
        f.as_ptr() as *const FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return (*f).call(basic_string_convert_14(LvalueRef::bind(args))) as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __make_comp_proj_19(
    comp_: LvalueRef<std_greater_void_>,
    proj_: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
    >,
) -> FnPtr<Generic> {
    let comp_ = comp_.as_ptr() as *mut std_greater_void_;
    let proj_ = proj_.as_ptr()
        as *mut FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >;
    return lambda!(
        Generic,
        {
            let comp_: *mut std_greater_void_ = comp_;
            let proj_: *mut FnPtr<
                fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
            > = proj_;
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_1 = __invoke_9(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_2 = __invoke_9(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_10(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_1),
                        RvalueRef::bind(&mut __tmp_2),
                    )
                }
            };
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_3 = __invoke_9(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_4 = __invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_10(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_3),
                        RvalueRef::bind(&mut __tmp_4),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_6: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_5 = __invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_6 = __invoke_9(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_10(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_5),
                        RvalueRef::bind(&mut __tmp_6),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_7 = __invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_8 = __invoke_16(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_10(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_7),
                        RvalueRef::bind(&mut __tmp_8),
                    )
                }
            };
        }
    );
}
pub unsafe fn __make_comp_proj_20(
    comp_: LvalueRef<std_ranges_less>,
    proj_: LvalueRef<FnPtr<Generic>>,
) -> FnPtr<Generic> {
    let comp_ = comp_.as_ptr() as *mut std_ranges_less;
    let proj_ = proj_.as_ptr() as *mut FnPtr<Generic>;
    return lambda!(
        Generic,
        {
            let comp_: *mut std_ranges_less = comp_;
            let proj_: *mut FnPtr<Generic> = proj_;
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_9: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                temporary!(__tmp_10: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_9 = __invoke_11(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_10 = __invoke_11(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_12(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_9),
                        RvalueRef::bind(&mut __tmp_10),
                    )
                }
            };
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_11: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                temporary!(__tmp_12: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_11 = __invoke_11(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_12 = __invoke_17(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_12(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_11),
                        RvalueRef::bind(&mut __tmp_12),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_13: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                temporary!(__tmp_14: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_13 = __invoke_17(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_14 = __invoke_11(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_12(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_13),
                        RvalueRef::bind(&mut __tmp_14),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            let rhs_ = rhs_.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
            return {
                temporary!(__tmp_15: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                temporary!(__tmp_16: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_15 = __invoke_17(LvalueRef::bind(proj_), LvalueRef::bind(lhs_),)
                    );
                    temporary!(
                        __tmp_16 = __invoke_17(LvalueRef::bind(proj_), LvalueRef::bind(rhs_),)
                    );
                    __invoke_12(
                        LvalueRef::bind(comp_),
                        RvalueRef::bind(&mut __tmp_15),
                        RvalueRef::bind(&mut __tmp_16),
                    )
                }
            };
        }
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___sort_fn {
    __empty: EmptyObject,
}
impl std_ranges___sort_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        first_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        last_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        mut comp_: std_greater_void_,
        mut proj_: FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >,
    ) {
        let first_ = first_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let last_ = last_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let this = this.as_ptr() as *const std_ranges___sort_fn;
        object!(
            lasti_,
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
            |lasti_| {
                temporary!(__tmp_17: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
                temporary!(__tmp_18: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_17,
                        Constructor::construct(&raw mut __tmp_17, ((first_).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_18,
                        Constructor::construct(&raw mut __tmp_18, ((last_).bind_lvalue_const(),))
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_7)) ) , lasti_ , ParameterObject::bind(& mut __tmp_17) , ParameterObject::bind(& mut __tmp_18) , )
                }
            }
        );
        {
            temporary!(__tmp_19: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_19,
                    Constructor::construct(&raw mut __tmp_19, ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_20,
                    Constructor::construct(&raw mut __tmp_20, ((&mut lasti_).bind_lvalue_const(),))
                );
                sort_21(
                    ParameterObject::bind(&mut __tmp_19),
                    ParameterObject::bind(&mut __tmp_20),
                    __make_comp_proj_19(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            }
        };
        Constructor::construct(__return, ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        first_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        last_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        mut comp_: std_ranges_less,
        mut proj_: FnPtr<Generic>,
    ) {
        let first_ = first_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let last_ = last_.as_ptr()
            as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
        let this = this.as_ptr() as *const std_ranges___sort_fn;
        object!(
            lasti_,
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
            |lasti_| {
                temporary!(__tmp_21: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
                temporary!(__tmp_22: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_21,
                        Constructor::construct(&raw mut __tmp_21, ((first_).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_22,
                        Constructor::construct(&raw mut __tmp_22, ((last_).bind_lvalue_const(),))
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_7)) ) , lasti_ , ParameterObject::bind(& mut __tmp_21) , ParameterObject::bind(& mut __tmp_22) , )
                }
            }
        );
        {
            temporary!(__tmp_23: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            temporary!(__tmp_24: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_23,
                    Constructor::construct(&raw mut __tmp_23, ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_24,
                    Constructor::construct(&raw mut __tmp_24, ((&mut lasti_).bind_lvalue_const(),))
                );
                sort_22(
                    ParameterObject::bind(&mut __tmp_23),
                    ParameterObject::bind(&mut __tmp_24),
                    __make_comp_proj_20(LvalueRef::bind(&mut comp_), LvalueRef::bind(&mut proj_)),
                )
            }
        };
        Constructor::construct(__return, ((&mut lasti_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        r_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
        mut comp_: std_greater_void_,
        mut proj_: FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >,
    ) {
        let this = this.as_ptr() as *const std_ranges___sort_fn;
        let r_ = r_.as_ptr() as *mut CxxVector<std_unique_ptr_Person__std_default_delete_Person__>;
        {
            temporary!(__tmp_25: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            temporary!(__tmp_26: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            {
                let __object = &raw const (*this);
                temporary!(__tmp_25, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_1)) ) , &raw mut __tmp_25 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_26, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_2)) ) , &raw mut __tmp_26 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_ ( LvalueRef::bind(__object) , __return , ParameterObject::bind(& mut __tmp_25) , ParameterObject::bind(& mut __tmp_26) , comp_ , proj_ .move_from() , )
            }
        };
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        r_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
        mut comp_: std_ranges_less,
        mut proj_: FnPtr<Generic>,
    ) {
        let this = this.as_ptr() as *const std_ranges___sort_fn;
        let r_ = r_.as_ptr() as *mut CxxVector<std_unique_ptr_Person__std_default_delete_Person__>;
        {
            temporary!(__tmp_27: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            temporary!(__tmp_28: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
            {
                let __object = &raw const (*this);
                temporary!(__tmp_27, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_1)) ) , &raw mut __tmp_27 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_28, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_2)) ) , &raw mut __tmp_28 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_ ( LvalueRef::bind(__object) , __return , ParameterObject::bind(& mut __tmp_27) , ParameterObject::bind(& mut __tmp_28) , comp_ , proj_ .move_from() , )
            }
        };
        return;
    }
}
pub static mut sort_23: std::cell::LazyCell<std_ranges___sort_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___sort_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___max_element_fn {
    __empty: EmptyObject,
}
impl std_ranges___max_element_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        first_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
        mut comp_: std_ranges_less,
        mut proj_: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>,
    ) {
        let first_ = first_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let last_ = last_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
        let this = this.as_ptr() as *const std_ranges___max_element_fn;
        if Cpp17EqualityComparable::is_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            Constructor::construct(__return, ((first_).bind_rvalue(),));
            return;
        }
        object!(i_, RandomAccessIterator<Vec<libc::c_char>>, |i_| {
            Constructor::construct(i_, ((first_).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (PrefixIncrement::prefix_increment((&mut i_).bind_lvalue()).as_ptr())
                .bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            if {
                temporary!(__tmp_29: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_30: u64 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_29 = __invoke_13(
                            LvalueRef::bind(&mut proj_),
                            LvalueRef::bind(
                                &mut (*((Indirection::indirection((first_).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>))
                            ),
                        )
                    );
                    temporary!(
                        __tmp_30 = __invoke_13(
                            LvalueRef::bind(&mut proj_),
                            LvalueRef::bind(
                                &mut (*((Indirection::indirection((&mut i_).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>))
                            ),
                        )
                    );
                    __invoke_15(
                        LvalueRef::bind(&mut comp_),
                        RvalueRef::bind(&mut __tmp_29),
                        RvalueRef::bind(&mut __tmp_30),
                    )
                }
            } {
                CopyAssignable::copy_assign((first_).bind_lvalue(), (&mut i_).bind_lvalue_const())
                    .as_ptr();
            }
        }
        Constructor::construct(__return, ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        r_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
        mut comp_: std_ranges_less,
        mut proj_: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>,
    ) {
        let this = this.as_ptr() as *const std_ranges___max_element_fn;
        let r_ = r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        {
            temporary!(__tmp_31: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_32: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let __object = &raw const (*this);
                temporary!(__tmp_31, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_1)) ) , &raw mut __tmp_31 , LvalueRef ::bind ( r_ ) , ) );
                temporary!(__tmp_32, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_2)) ) , &raw mut __tmp_32 , LvalueRef ::bind ( r_ ) , ) );
                std_ranges___max_element_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less ( LvalueRef::bind(__object) , __return , ParameterObject::bind(& mut __tmp_31) , ParameterObject::bind(& mut __tmp_32) , comp_ , proj_ .move_from() , )
            }
        };
        return;
    }
}
pub static mut max_element_24: std::cell::LazyCell<std_ranges___max_element_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___max_element_fn>::default() });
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
pub unsafe fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<CxxAllocator<*const libc::c_char>>>,
    args: LvalueRef<Const<*const libc::c_char>>,
) -> *mut *const libc::c_char {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*const libc::c_char>;
    let args = args.as_ptr() as *const *const libc::c_char;
    {
        return Box::leak(Box::new(*args)) as *mut *const libc::c_char;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_27 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_28 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____{
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, std_function_int__int__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____::constructor_1_1(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_29 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____{
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____::constructor_2_2(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_30 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_31 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_32 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)> >>, args: RvalueRef<(Vec<libc::c_char>, std_function_int__int__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____{
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, std_function_int__int__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_33(
    allocator: LvalueRef<Const<CxxAllocator<*const libc::c_char>>>,
    args: LvalueRef<Const<*const libc::c_char>>,
) -> *mut *const libc::c_char {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*const libc::c_char>;
    let args = args.as_ptr() as *const *const libc::c_char;
    {
        return __cpp2rust_new_node_26(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_34(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___,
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
pub unsafe fn __cpp2rust_delete_35(
    allocator: LvalueRef<Const<CxxAllocator<*const libc::c_char>>>,
    mut object: *mut *const libc::c_char,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<*const libc::c_char>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_36(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__,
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
pub unsafe fn __cpp2rust_delete_37(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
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
pub unsafe fn __cpp2rust_copied_38(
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
pub unsafe fn __cpp2rust_copied_39(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
) {
    let allocator =
        allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_40(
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
pub unsafe fn __cpp2rust_same_allocator_41(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_42(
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
pub unsafe fn __cpp2rust_takes_memory_43(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_44(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>,
) {
    let allocator =
        allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_46(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_47(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>>>,
) {
    let allocator =
        allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_void_ {
    __empty: EmptyObject,
}
impl std_equal_to_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ = *a;
            operator_eq_48(_a, basic_string_convert_14(LvalueRef::bind(b)))
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_void_ {
    __empty: EmptyObject,
}
impl std_greater_void_ {
    pub unsafe fn operator_call_1_int_int(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: RvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *const std_greater_void_;
        let a = a.as_ptr() as *mut i32;
        let b = b.as_ptr() as *mut i32;
        return (*a) > (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return libcc2rs::is_lt(StrongOrdering::from((*a).compare_chars((*b).chars())));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_negate_int_ {
    __empty: EmptyObject,
}
impl std_negate_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, a: LvalueRef<Const<i32>>) -> i32 {
        let this = this.as_ptr() as *const std_negate_int_;
        let a = a.as_ptr() as *const i32;
        return -(*a);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value =  value.as_ptr() as *const (Vec<libc::c_char>, std_function_int__int__)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_36 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  = ( * this ) . __node_ ; __cpp2rust_delete_37 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    pub __slots_: *mut *mut *const libc::c_char,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut *const libc::c_char,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<*const libc::c_char> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> LvalueRef<*const libc::c_char> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
        return LvalueRef::bind(
            &mut (*(*(*this).__slots_.offset(
                ((((*this).__position_).wrapping_add(n as usize)) & ((*this).__mask_)) as isize,
            ))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_const_char_ptr__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_const_char_ptr__false_;
        let mut old: std___cpp2rust_deque_iterator_const_char_ptr__false_ = *this;
        (*this).__position_.prefix_inc();
        return old;
    }
    pub unsafe fn operator_dec_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_const_char_ptr__false_;
        (*this).__position_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_10(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_const_char_ptr__false_;
        let mut old: std___cpp2rust_deque_iterator_const_char_ptr__false_ = *this;
        (*this).__position_.prefix_dec();
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_const_char_ptr__false_;
        (*this).__position_ = ((*this).__position_).wrapping_add(n as usize);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_const_char_ptr__false_;
        (*this).__position_ = ((*this).__position_).wrapping_sub(n as usize);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
        return {
            let mut __v: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_const_char_ptr__false_::constructor_2(
                &raw mut __v,
                (*this).__slots_,
                (*this).__mask_,
                ((*this).__position_).wrapping_add(n as usize),
            );
            __v
        };
    }
    pub unsafe fn operator_sub(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
        return {
            let mut __v: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_const_char_ptr__false_::constructor_2(
                &raw mut __v,
                (*this).__slots_,
                (*this).__mask_,
                ((*this).__position_).wrapping_sub(n as usize),
            );
            __v
        };
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type DifferenceType = isize;
    type ValueType = *const libc::c_char;
    type Pointer = *mut *const libc::c_char;
    type Reference = LvalueRef<*const libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_deque_iterator_const_char_ptr__false_ {
                __slots_: std::ptr::null_mut(),
                __mask_: 0_usize,
                __position_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_const_char_ptr__true_ {
    pub __slots_: *mut *mut *const libc::c_char,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_const_char_ptr__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_const_char_ptr__true_ {
    type DifferenceType = isize;
    type ValueType = *const libc::c_char;
    type Pointer = *const *const libc::c_char;
    type Reference = LvalueRef<Const<*const libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_sub_49(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
) -> isize {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
    return (((*a).__position_).wrapping_sub((*b).__position_)) as isize;
}
pub unsafe fn operator_eq_50(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_cmp_51(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_const_char_ptr__false_;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let _a: *const std___cpp2rust_deque_iterator_const_char_ptr__false_ = a;
            operator_sub_49(LvalueRef::bind(_a), LvalueRef::bind(b))
        }),
        &(0_isize),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    slots_: *mut *mut *const libc::c_char,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<*const libc::c_char>,
}
impl std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<*const libc::c_char>>,
        allocator: LvalueRef<Const<CxxAllocator<*const libc::c_char>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<*const libc::c_char>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<*const libc::c_char>;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        {
            let _first: *const *const libc::c_char = (*values).begin();
            let _last: *const *const libc::c_char = (*values).end();
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__append_70_const_char_ptrconst_ptr ( LvalueRef::bind(this ) , _first , _last , )
        };
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        return std_deque_const_char_ptr__std_allocator_const_char_ptr__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        return {
            let _index: usize = (*this).size_;
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<*const libc::c_char> {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn push_back_45(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<*const libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        let value = value.as_ptr() as *const *const libc::c_char;
        {
            let __object = this;
            let _value: *mut *const libc::c_char  = std_deque_const_char_ptr__std_allocator_const_char_ptr__::__new_63_const_char_ptrconst_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        {
            let _value: *mut *const libc::c_char = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::pop_front(LvalueRef::bind(
                this,
            ));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut *const libc::c_char) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        __cpp2rust_delete_35(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_ptr() as *const std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_const_char_ptr__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut *const libc::c_char = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut *const libc::c_char]>>(),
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
                        / ::std::mem::size_of::<*mut *const libc::c_char>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut *const libc::c_char) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        std_deque_const_char_ptr__std_allocator_const_char_ptr__::__reserve_one(LvalueRef::bind(
            this,
        ));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_const_char_ptrconst_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<*const libc::c_char>>,
    ) -> *mut *const libc::c_char {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        let args = args.as_ptr() as *const *const libc::c_char;
        return __cpp2rust_new_element_33(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_const_char_ptrconst_ptr(
        this: LvalueRef<Self>,
        mut first: *const *const libc::c_char,
        mut last: *const *const libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        'loop_: while (first) != (last) {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(&(*first)),
            );
            first.prefix_inc();
        }
    }
}
impl Destructible for std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_const_char_ptr__std_allocator_const_char_ptr__;
        std_deque_const_char_ptr__std_allocator_const_char_ptr__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut *const libc::c_char>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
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
pub struct std_hash_std_basic_string_view_char__std_char_traits_char___ {
    __empty: EmptyObject,
}
impl std_hash_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> usize {
        let this =
            this.as_ptr() as *const std_hash_std_basic_string_view_char__std_char_traits_char___;
        let chars = chars.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return {
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            StringHash::hash(
                &(*temporary!(
                    __tmp_33 = std::slice::from_raw_parts(
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            &raw const (*chars)
                        ),),
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            &raw const (*chars)
                        ),)
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                )),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i64) -> i64>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i64) -> i64>;
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_callback_styles_cpp_69_15_(
                RvalueRef::bind(f),
            ),
        );
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_2(this: *mut Self, f: RvalueRef<std_negate_int_>) {
        let f = f.as_ptr() as *mut std_negate_int_;
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_struct_std_negate_int_(RvalueRef::bind(f)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_int__int__>>) {
        let other = other.as_ptr() as *const std_function_int__int__;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_int__int_::clone_virtual(
                LvalueRef::bind(&raw const (*((*other).callable_).cast_const())),
            );
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_int__int__>) {
        let other = other.as_ptr() as *mut std_function_int__int__;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_callback_styles_cpp_69_15_(
        f: RvalueRef<FnPtr<fn(i64) -> i64>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(i64) -> i64>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    unsafe fn make_17_struct_std_negate_int_(
        f: RvalueRef<std_negate_int_>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut std_negate_int_;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_negate_int___int__int_ = Box::leak(
                    Box::new(<std___cpp2rust_callable_std_negate_int___int__int_>::zero_init()),
                );
                std___cpp2rust_callable_std_negate_int___int__int_::constructor_2(
                    __p,
                    RvalueRef::bind(f),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl Default for std_function_int__int__ {
    fn default() -> Self {
        unsafe {
            std_function_int__int__ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i64) -> i64>,
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i64) -> i64>>>) {
        let f = f.as_ptr() as *const FnPtr<fn(i64) -> i64>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i64) -> i64>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i64) -> i64>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_;
        {
            return (*this).f_.call((args) as i64) as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_;
        return LvalueRef::bind(
            (type_info_of_52(c"Z4mainE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_callable_std_negate_int___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: std_negate_int_,
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_std_negate_int___int__int_>(
                c"St19__cpp2rust_callableISt6negateIiEiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_negate_int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_negate_int___int__int_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_std_negate_int___int__int_>(
                    )
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_negate_int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_negate_int___int__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std___cpp2rust_callable_std_negate_int___int__int_,
                    __base
                )
                    as *mut std___cpp2rust_callable_std_negate_int___int__int_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable_std_negate_int___int__int_::call(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_std_negate_int___int__int_,
                        __base
                    )
                        as *mut std___cpp2rust_callable_std_negate_int___int__int_),
                    __a0,
                )
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable_std_negate_int___int__int_::clone(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_std_negate_int___int__int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_std_negate_int___int__int_,
                ))
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable_std_negate_int___int__int_::type_(LvalueRef::bind(
                    derived_ptr!(
                        __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_,
                        std___cpp2rust_callable_std_negate_int___int__int_,
                        __base
                    )
                        as *const std___cpp2rust_callable_std_negate_int___int__int_,
                ))
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_negate_int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_callable_std_negate_int___int__int_,
                __base
            ) as *mut std___cpp2rust_callable_base_int__int_),
            __a0,
        )
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_negate_int___int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_std_negate_int___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_negate_int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_callable_std_negate_int___int__int_,
            __base
        )
            as *const std___cpp2rust_callable_base_int__int_))
    }
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_std_negate_int___int__int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_std_negate_int___int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_std_negate_int___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<std_negate_int_>>) {
        let f = f.as_ptr() as *const std_negate_int_;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<std_negate_int_>) {
        let f = f.as_ptr() as *mut std_negate_int_;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write(*f);
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_std_negate_int___int__int_;
        {
            return std_negate_int_::operator_call(
                LvalueRef::bind(&raw const (*this).f_),
                LvalueRef::bind(&args),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this = this.as_ptr() as *const std___cpp2rust_callable_std_negate_int___int__int_;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable_std_negate_int___int__int_ = Box::leak(
                    Box::new(<std___cpp2rust_callable_std_negate_int___int__int_>::zero_init()),
                );
                std___cpp2rust_callable_std_negate_int___int__int_::constructor_1(
                    __p,
                    LvalueRef::bind(&(*this).f_),
                );
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std___cpp2rust_callable_std_negate_int___int__int_;
        return LvalueRef::bind(
            (type_info_of_52(c"St6negateIiE".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_std_negate_int___int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_std_negate_int___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_callable_std_negate_int___int__int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_callable_std_negate_int___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_);
    }
}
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(Vec<libc::c_char>, i32) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, i32),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
} }
pub unsafe fn __cpp2rust_next_bucket_count_54(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_55))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_56))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_56))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ =   * this   ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_eq_57(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: Hash,
    equal_: std_equal_to_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, mut buckets: usize , hash: LvalueRef<Const<Hash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>  ; let hash =  hash.as_ptr() as *const Hash  ; let equal =  equal.as_ptr() as *const std_equal_to_void_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const (Vec<libc::c_char>, i32)  = (  * values   ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (  * values   ).end() ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_all_86_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_38 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; { let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_14 ( LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_83_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; __cpp2rust_delete_36 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_34: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_34 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_57 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_34 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_83_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_54 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut code : usize = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , basic_string_convert_14 ( LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_83_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} pub unsafe fn find_66_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v,  base_ptr!(  { let __object = ( this ) .cast_const() ; let _key: *const std_basic_string_view_char__std_char_traits_char__  = key ; let _code: usize  = Hash :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * key   , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_97_class_std_basic_string_view_char_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __new_83_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_27 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_30 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_31 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_86_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_97_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} unsafe fn __find_97_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_46 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_42 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_55: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_56: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, mut __a1: usize , __a2: LvalueRef<Const<Hash >>, __a3: LvalueRef<Const<std_equal_to_void_ >>, __a4: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>  ; let __a2 =  __a2.as_ptr() as *const Hash  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_void_  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
} }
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
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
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
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = BidirectionalIteratorTag ; }
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *const Vec<libc::c_char> ; type Reference = LvalueRef<Const<Vec<libc::c_char> >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_58(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_59(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let allocator =  allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>  ; (&raw mut (*this).end_).write( Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_6(this: *mut Self, values: ParameterObject<CxxInitializerList<Vec<libc::c_char>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>  ; (&raw mut (*this).end_).write( Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(Default::default() ); std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
{ temporary!(__tmp_35: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_35 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _first: *const Vec<libc::c_char>  = (  * values   ).begin() ; let _last: *const Vec<libc::c_char>  = (  * values   ).end() ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(__object) , _position , _first , _last , ) }   } ;
} pub unsafe fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * ( * this ) . end_ ) . next ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * this ) . end_ ) ;
__v } ;
} pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return   ( ( * this ) . size_ ) == ( 0_usize )   ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return ( * this ) . size_ ;
} pub unsafe fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . next , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) . value ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let mut link : *mut std___cpp2rust_list_link = ( * ( * this ) . end_ ) . next ;
;
;
'loop_: while   ( link ) != ( ( * this ) . end_ )   { let mut next : *mut std___cpp2rust_list_link = ( * link ) . next ;
;
;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this ) ,  derived_ptr!(link , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___   , ) ;
link = next ;
} std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn splice_58 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   ( this ) != (   other   )   { { temporary!(__tmp_36: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());temporary!(__tmp_37: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _other: *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = other ; let _first: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_36 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; let _last: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_37 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_62 ( LvalueRef::bind(__object) , position , LvalueRef ::bind ( _other ) , _first , _last , ) }   } ;
} } pub unsafe fn splice_60 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, mut element : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if (   ( position . __link_ ) != ( element . __link_ )   ) && (   ( position . __link_ ) != ( ( * element . __link_ ) . next )   ) {   { let __object = this ; let _next: *mut std___cpp2rust_list_link  = position . __link_ ; let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink ( LvalueRef::bind(&raw mut ( * other ) ) , element . __link_ , ) , __base) as *mut std___cpp2rust_list_link   ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(__object) , _next , _link , ) }   ;
} } pub unsafe fn splice_62 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, mut first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & position ; operator_eq_58 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { ;
return ;
;
} 'loop_: while ! (   { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = & first ; operator_eq_58 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   ) { let mut link : *mut std___cpp2rust_list_link = first . __link_ ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut first ) , ) ;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this ) , position . __link_ ,  base_ptr!(std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink ( LvalueRef::bind(&raw mut ( * other ) ) , link , ) , __base) as *mut std___cpp2rust_list_link   , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; __cpp2rust_delete_34 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; ( * ( * this ) . end_ ) . next = ( * this ) . end_ ;
( * ( * this ) . end_ ) . previous = ( * this ) . end_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __link ( this: LvalueRef<Self> , mut next : *mut std___cpp2rust_list_link , mut link : *mut std___cpp2rust_list_link , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; ( * link ) . next = next ;
( * link ) . previous = ( * next ) . previous ;
( * ( * next ) . previous ) . next = link ;
( * next ) . previous = link ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} unsafe fn __unlink ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_list_link , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; ( * ( * link ) . previous ) . next = ( * link ) . next ;
( * ( * link ) . next ) . previous = ( * link ) . previous ;
( * this ) . size_ .prefix_dec() ;
return  derived_ptr!(link , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___   ;
} pub unsafe fn insert_52_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut first : *const Vec<libc::c_char> , mut last : *const Vec<libc::c_char> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let mut before : *mut std___cpp2rust_list_link = ( * position . __link_ ) . previous ;
;
;
'loop_: while   ( first ) != ( last )   {   { let __object = this ; let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_list_link   ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(__object) , position . __link_ , _link , ) }   ;
first .prefix_inc() ;
} return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(&raw mut __v, ( * before ) . next ) ;
__v } ;
} pub unsafe fn remove_if_65_class__lambda_at_callback_styles_cpp_60_15_ ( this: LvalueRef<Self> , mut pred : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool > , ) -> usize { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; object!(removed, std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(LvalueRef::bind(& ( * this ) . allocator_ ))); ;
;
let mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this ) , ) ;
;
;
'loop_: while { temporary!(__tmp_38: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_38 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ); operator_eq_59 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_38 ) , ) }   ) } { let mut current : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = position ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
if pred .call ( basic_string_convert_14 ( LvalueRef ::bind ( & ( * ((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const current ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) , ) { { temporary!(__tmp_39: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());  { let __object = &raw mut removed ; let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_39 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut removed ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_60 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( & mut ( * this ) ) , { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& current )) ;
__v } , ) }   } ;
} } return   std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const removed ) , ) as usize   ;
} pub unsafe fn merge_70_class__lambda_at_callback_styles_cpp_56_10_ ( this: LvalueRef<Self> , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, mut compare : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool > , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let other =  other.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   ( this ) == (   other   )   { ;
return ;
;
} let mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this ) , ) ;
;
;
'loop_: while { temporary!(__tmp_40: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());( ! (   { let _a: *const std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_  = & position ; temporary!(__tmp_40 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ); operator_eq_59 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_40 ) , ) }   ) ) && ( ! ( std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind(&raw const ( * other ) ) , ) ) ) } { if   { let _a: std_basic_string_view_char__std_char_traits_char__  = basic_string_convert_14 ( LvalueRef ::bind (  (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_36 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ; let _b: std_basic_string_view_char__std_char_traits_char__  = basic_string_convert_14 ( LvalueRef ::bind ( & ( * ((std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ; compare .call ( _a , _b , ) }   { { temporary!(__tmp_41: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _other: *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = other ; let _element: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_41 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_60 ( LvalueRef::bind(__object) , { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& position )) ;
__v } , LvalueRef ::bind ( _other ) , _element , ) }   } ;
} else { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } { temporary!(__tmp_42: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_42 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_58 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( other ) , ) }   } ;
} pub unsafe fn sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( this: LvalueRef<Self> , mut compare : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool > , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; if   ( ( * this ) . size_ ) < ( 2_usize )   { ;
return ;
;
} object!(half, std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(LvalueRef::bind(& ( * this ) . allocator_ ))); ;
;
let mut middle : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this ) , ) ;
;
;
{ let mut i : usize = ( ( * this ) . size_ ) . wrapping_div ( 2_usize ) ;
;
;
'loop_: while   ( i ) > ( 0_usize )   { 'for_body: { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut middle ) , ) ;
} i .prefix_dec() ;
} } { temporary!(__tmp_43: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());temporary!(__tmp_44: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());  { let __object = &raw mut half ; let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_43 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut half ) , ) ) )) ;
__v } ; let _other: *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = & mut ( * this ) ; let _last: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_44 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_62 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( _other ) , { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(& middle )) ;
__v } , _last , ) }   } ;
let mut rest : Rest_60 = Rest_60 { self_ : & mut ( * this ) , half : & mut half , } ;
;
let _dtor_rest = DestroyGuard::new(&raw mut rest) ;
;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(this ) , compare .copy_from() , ) ;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(&raw mut half ) , compare .copy_from() , ) ;
std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::merge_70_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut half ) , compare .copy_from() , ) ;
} unsafe fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; let args =  args.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_25 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  ; std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_60 { pub self_ : *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , pub half : *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl Destructible for Rest_60 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Rest_60;
        {
            temporary!(__tmp_45: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_45 = std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(&raw mut ( * ( * this ) . self_ ) ) , ) ) )) ;
__v } ;
                let _other: *mut std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  = ( * this ) . half ;
                std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_58 ( LvalueRef::bind(__object) , _position , LvalueRef ::bind ( _other ) , )
            }
        };
    }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>, ) { let args =  args.as_ptr() as *const (Vec<libc::c_char>, std_function_int__int__)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, std_function_int__int__) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, std_function_int__int__)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace( &mut ( * key )  , vec![0]) ) ;
(&raw mut (*&raw mut (*this).value).1).write(<std_function_int__int__ >::default() ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, std_function_int__int__),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct( &raw mut (*this).value , ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
} }
pub unsafe fn __cpp2rust_tree_next_61(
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
pub unsafe fn __cpp2rust_tree_previous_62(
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
pub unsafe fn __cpp2rust_tree_replace_63(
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
pub unsafe fn __cpp2rust_tree_rotate_left_64(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_63(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_65(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_63(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_66(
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
                __cpp2rust_tree_rotate_left_64(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_65(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_65(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_64(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, std_function_int__int__) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, std_function_int__int__) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ ) ) . value as *mut (Vec<libc::c_char>, std_function_int__int__)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_61 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_61 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_function_int__int__) ; type Pointer = *mut (Vec<libc::c_char>, std_function_int__int__) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_function_int__int__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_function_int__int__) ; type Pointer = *const (Vec<libc::c_char>, std_function_int__int__) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_67(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    allocator_: CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, std_function_int__int__)> >, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, std_function_int__int__)>  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(this ) , ) ;
  { let _first: *const (Vec<libc::c_char>, std_function_int__int__)  = (  * values   ).begin() ; let _last: *const (Vec<libc::c_char>, std_function_int__int__)  = (  * values   ).end() ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) }   ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_39 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) , value: LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, std_function_int__int__)  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ , value: LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let value =  value.as_ptr() as *const (Vec<libc::c_char>, std_function_int__int__)  ; { return { temporary!(__tmp_46: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_46, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_46 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; __cpp2rust_delete_37 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_41 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_47: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = & position ; temporary!(__tmp_47 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_67 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_47 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_48: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_48 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_function_int__int__) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_62 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_66 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; { return { temporary!(__tmp_49: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_49, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_49 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, std_function_int__int__) , mut last : *const (Vec<libc::c_char>, std_function_int__int__) , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; 'loop_: while   ( first ) != ( last )   { { { temporary!(__tmp_50: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_50 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * first ) ) , ) }   } ;
} first .prefix_inc() ;
} } unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, std_function_int__int__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, std_function_int__int__)  ; return __cpp2rust_new_node_28 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_29 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, std_function_int__int__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, std_function_int__int__)  ; return __cpp2rust_new_node_32 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_47 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_43 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, std_function_int__int__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_function_int__int____value_compare {
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___std_function_int__int____value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_function_int__int__ > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_51: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_51, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_51 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_function_int__int__ > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_52: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_  = & position ; temporary!(__tmp_52 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_67 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_52 ) , ) }   } { std::process::abort() ;
} return LvalueRef ::bind ( & mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , )   ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, std_function_int__int__)> >, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, std_function_int__int__)>  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
} pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_53: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  =   { temporary!(__tmp_53 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_53 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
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
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_69(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_69(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_54: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_54 = 0 as libc::c_char);
                char_traits_eq_70(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_54),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub unsafe fn operator_eq_48(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_0(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Person_ {
    __empty: EmptyObject,
}
impl std_default_delete_Person_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Person) {
        let this = this.as_ptr() as *const std_default_delete_Person_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Person>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut Person,
        _a1: LvalueRef<std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ {
    pub pointer_: *mut Person,
}
impl std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Person) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Person) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        let mut deleter: std_default_delete_Person_ = <std_default_delete_Person_>::default();
        std_default_delete_Person_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut Person) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        let mut old: *mut Person = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_>,
    ) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        let other = other.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        let mut p: *mut Person = (*this).pointer_;
        (*this).pointer_ = (*other).pointer_;
        (*other).pointer_ = p;
    }
    pub unsafe fn __assign_8_struct_Person_ptr_struct_std_default_delete_struct_Person__1(
        this: LvalueRef<Self>,
        mut p: *mut Person,
        _a1: LvalueRef<std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_>,
    ) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        let _a1 = _a1.as_ptr()
            as *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_;
        std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl std_unique_ptr_Person__std_default_delete_Person__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Person) {
        std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_Person__std_default_delete_Person__ {
    data_: std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_,
}
impl std_unique_ptr_Person__std_default_delete_Person__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_Person__std_default_delete_Person__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Person {
        let this = this.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut Person {
        let this = this.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        let mut p: *mut Person = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
    ) {
        let this = this.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        let other = other.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        {
            let _other: *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__swap(
                LvalueRef::bind(&raw mut (*this).data_),
                LvalueRef::bind(_other),
            )
        };
    }
}
impl Destructible for std_unique_ptr_Person__std_default_delete_Person__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Person = (*this).data_.pointer_;
                std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_Person__std_default_delete_Person__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
    ) -> LvalueRef<std_unique_ptr_Person__std_default_delete_Person__> {
        let this = this.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        let other = other.as_ptr() as *mut std_unique_ptr_Person__std_default_delete_Person__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut Person = std_unique_ptr_Person__std_default_delete_Person__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__assign_8_struct_Person_ptr_struct_std_default_delete_struct_Person__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_71(
    __return: *mut std_unique_ptr_Person__std_default_delete_Person__,
    args: RvalueRef<Person>,
) {
    let args = args.as_ptr() as *mut Person;
    std_unique_ptr_Person__std_default_delete_Person__::constructor_3_1(__return, {
        let __p: *mut Person = Box::leak(Box::new(<Person>::zero_init()));
        Person::constructor_3(__p, RvalueRef::bind(args));
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_ {
    c: CxxVector<Person>,
    comp: ByAge,
}
impl std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c, ());
        (&raw mut (*this).comp).write(<ByAge>::default());
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Person>> {
        let this = this.as_ptr()
            as *const std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_;
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_18(this: LvalueRef<Self>, value: RvalueRef<Person>) {
        let this = this.as_ptr()
            as *mut std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_;
        let value = value.as_ptr() as *mut Person;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), (value).bind_rvalue());
        {
            temporary!(__tmp_55: RandomAccessIterator<Person> = ZeroInitialization::zero_init());
            temporary!(__tmp_56: RandomAccessIterator<Person> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_55 = ((*this).c).begin());
                temporary!(__tmp_56 = ((*this).c).end());
                let _comp: ByAge = (*this).comp;
                push_heap_72(
                    ParameterObject::bind(&mut __tmp_55),
                    ParameterObject::bind(&mut __tmp_56),
                    _comp,
                )
            }
        };
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        _a0: RvalueRef<
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_;
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ {
    _M_value: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>,
}
impl std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<
            fn(std_basic_string_view_char__std_char_traits_char__) -> usize,
        >::new(
            |mut s: std_basic_string_view_char__std_char_traits_char__| -> usize {
                unsafe {
                    return std_basic_string_view_char__std_char_traits_char__::size(
                        LvalueRef::bind(&raw const s),
                    );
                }
            },
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        t_: RvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>,
    ) {
        let t_ = t_.as_ptr()
            as *mut FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>> {
        let this =
            this.as_ptr() as *mut std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>>
    {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__;
        return LvalueRef::bind(&(*this)._M_value);
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .copy_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16___ > , pub _M_arg : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__  ; let r_ =  r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>  ; return { temporary!(__tmp_57: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_callback_styles_cpp_71_16__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_57 = <std_ranges_views__Transform >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16___
{
    __empty: EmptyObject,
}pub unsafe fn operator_bitor_74 ( r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__{
    let r_ = r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__  ;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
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
    pub unsafe fn operator_call_1_class__lambda_at_callback_styles_cpp_71_16__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr()
            as *mut FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__::constructor_1_1(&raw mut __v, 0 , LvalueRef::bind(args_ )) ;
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let t_ =  t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>  ; (&raw mut (*this)._M_r).write( t_   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > , _M_r : *mut CxxVector<Vec<libc::c_char>> , }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn begin ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_1)) ) , __return , LvalueRef ::bind ( & mut ( * ( * this ) . _M_r ) ) , ) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *const std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_2)) ) , __return , LvalueRef ::bind ( & mut ( * ( * this ) . _M_r ) ) , ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_false_
{
    _M_end: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_true_
{
    _M_end: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
pub unsafe fn operator_eq_75(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  ;
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_76(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  ;
    return {
        let _a: *const RandomAccessIterator<Vec<libc::c_char>> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<Vec<libc::c_char>> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_77(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_ > , _M_current : RandomAccessIterator<Vec<libc::c_char>> , _M_parent : *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ , current_: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let current_ =  current_.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; Constructor::construct( &raw mut (*this)._M_current , ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  ; return   { let _f: *mut FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >  = & mut ( * ((std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > ) ) ; let _args: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; __invoke_13 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  ; PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_cmp_78(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_  ;
    return {
        let _a: *const RandomAccessIterator<Vec<libc::c_char>> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<Vec<libc::c_char>> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_77(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_ > , _M_current : RandomAccessIterator<Vec<libc::c_char>> , _M_parent : *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null() ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_  ; return   { let _f: *const FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >  = & ( * ((std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > ) ) ; let _args: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; __invoke_18 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16___ > , pub _M_base : std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , _M_fun : std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , mut fun_: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > , ) { (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__  ; { temporary!(__tmp_58: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_58, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_1)) ) , &raw mut __tmp_58 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__  ; { temporary!(__tmp_59: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_59, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_2)) ) , &raw mut __tmp_59 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} }
pub static mut _S_arity_79: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_80: std::cell::LazyCell<bool> =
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
    pub unsafe fn operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_callback_styles_cpp_71_16__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<libc::c_char>> >, f_: LvalueRef<Const<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__{
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ = r_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        let f_ = f_.as_ptr()
            as *const FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>;
        return {
            let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * f_ ) .copy_from() ) ;
            __v
        };
    }
}
pub static mut transform_81: std::cell::LazyCell<std_ranges_views__Transform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Transform>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Person {
    pub name: Vec<libc::c_char>,
    pub age: i32,
}
impl Person {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Person>) {
        let _a0 = _a0.as_ptr() as *mut Person;
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        (&raw mut (*this).age).write((*_a0).age);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).age).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ByAge {
    __empty: EmptyObject,
}
impl ByAge {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Person>>,
        b: LvalueRef<Const<Person>>,
    ) -> bool {
        let this = this.as_ptr() as *const ByAge;
        let a = a.as_ptr() as *const Person;
        let b = b.as_ptr() as *const Person;
        return ((*a).age) < ((*b).age);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Hash {
    __empty: EmptyObject,
}
impl Hash {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> usize {
        let this = this.as_ptr() as *const Hash;
        return {
            temporary!(__tmp_60: std_hash_std_basic_string_view_char__std_char_traits_char___ = ZeroInitialization::zero_init());
            std_hash_std_basic_string_view_char__std_char_traits_char___::operator_call(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_60 =
                            <std_hash_std_basic_string_view_char__std_char_traits_char___>::default(
                            )
                    ))),
                ),
                LvalueRef::bind(&s),
            )
        };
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
        v,
        CxxVector<std_unique_ptr_Person__std_default_delete_Person__>,
        |v| Constructor::construct(v, ())
    );
    {
        temporary!(__tmp_62: Person = ZeroInitialization::zero_init());
        temporary!(__tmp_61: std_unique_ptr_Person__std_default_delete_Person__ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(__tmp_61, {
                temporary!(
                    __tmp_62 = Person {
                        name: std::slice::from_raw_parts(
                            c"zoe".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"zoe".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        age: 30,
                    }
                );
                make_unique_71(&raw mut __tmp_61, RvalueRef::bind(&mut __tmp_62))
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_64: Person = ZeroInitialization::zero_init());
        temporary!(__tmp_63: std_unique_ptr_Person__std_default_delete_Person__ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(__tmp_63, {
                temporary!(
                    __tmp_64 = Person {
                        name: std::slice::from_raw_parts(
                            c"al".as_ptr(),
                            (0..).take_while(|&i| *(c"al".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        age: 20,
                    }
                );
                make_unique_71(&raw mut __tmp_63, RvalueRef::bind(&mut __tmp_64))
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_65: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_66: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_65 = (v).begin());
            temporary!(__tmp_66 = (v).end());
            sort_82(
                ParameterObject::bind(&mut __tmp_65),
                ParameterObject::bind(&mut __tmp_66),
                lambda!(Generic, {}, |a: LvalueRef<
                    Const<std_unique_ptr_Person__std_default_delete_Person__>,
                >,
                                      b: LvalueRef<
                    Const<std_unique_ptr_Person__std_default_delete_Person__>,
                >|
                 -> bool {
                    let a = a.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    let b = b.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    return ((*std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(
                        LvalueRef::bind(&raw const (*a)),
                    ))
                    .age)
                        < ((*std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(
                            LvalueRef::bind(&raw const (*b)),
                        ))
                        .age);
                }),
            )
        }
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(LvalueRef::bind(
            &raw const (*(v).element(0_usize)),
        )))
        .name)
            .as_ptr(),
    );
    {
        let mut __v: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> =
            ZeroInitialization::zero_init();
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut sort_23)) ) , &raw mut __v , LvalueRef ::bind ( & mut v ) , <std_greater_void_ >::default() , FnPtr::<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,) -> i32 >::new ( | p: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> i32 { unsafe { let p =  p.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__  ; return ( * std_unique_ptr_Person__std_default_delete_Person__ :: operator_arrow ( LvalueRef::bind(&raw const ( * p ) ) , ) ) . age ;
} } ) , ) ;
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(LvalueRef::bind(
            &raw const (*(v).element(0_usize)),
        )))
        .name)
            .as_ptr(),
    );
    {
        let mut __v: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> =
            ZeroInitialization::zero_init();
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut sort_23)) ) , &raw mut __v , LvalueRef ::bind ( & mut v ) , <std_ranges_less >::default() , lambda! ( Generic , { } , | p: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> std_basic_string_view_char__std_char_traits_char__ { let p =  p.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__  ; return basic_string_convert_14 ( LvalueRef ::bind ( & ( * std_unique_ptr_Person__std_default_delete_Person__ :: operator_arrow ( LvalueRef::bind(&raw const ( * p ) ) , ) ) . name ) , ) ;
} ) , ) ;
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(LvalueRef::bind(
            &raw const (*(v).element(0_usize)),
        )))
        .name)
            .as_ptr(),
    );
    object!(
        q,
        std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::constructor_1(
        )
    );
    {
        temporary!(__tmp_67: Person = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_67 = Person {
                    name: std::slice::from_raw_parts(
                        c"a".as_ptr(),
                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                    age: 1,
                }
            );
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::push_18(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_67),
            )
        }
    };
    {
        temporary!(__tmp_68: Person = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_68 = Person {
                    name: std::slice::from_raw_parts(
                        c"b".as_ptr(),
                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                    age: 5,
                }
            );
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::push_18(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_68),
            )
        }
    };
    {
        temporary!(__tmp_69: Person = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_69 = Person {
                    name: std::slice::from_raw_parts(
                        c"c".as_ptr(),
                        (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec(),
                    age: 3,
                }
            );
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::push_18(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_69),
            )
        }
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*((std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::top(
            LvalueRef::bind(&raw const q),
        ))
        .as_ptr() as *const Person))
            .name)
            .as_ptr(),
    );
    object!(l,  std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  , |l| { temporary!(__tmp_71: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_70: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_72: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(l, ParameterObject::bind(temporary!(__tmp_70 = CxxInitializerList::new(  temporary!(__tmp_71 = [ std::slice::from_raw_parts( c"bb" .as_ptr()  , (0..).take_while(|&i| *(c"bb" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , std::slice::from_raw_parts( c"ccc" .as_ptr()  , (0..).take_while(|&i| *(c"ccc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , ] )  as *const Vec<libc::c_char>   , 3) )) , LvalueRef::bind(temporary!(__tmp_72 = CxxAllocator::zero_init() ) ))  });
    std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(&raw mut l ) , FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool >::new ( | mut a : std_basic_string_view_char__std_char_traits_char__ , mut b : std_basic_string_view_char__std_char_traits_char__ , | -> bool { unsafe { return   ( std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const a ) , ) ) < ( std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const b ) , ) )   ;
} } ) , ) ;
    libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (  * ((std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_36 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).as_ptr()   , ) ;
    std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::remove_if_65_class__lambda_at_callback_styles_cpp_60_15_ ( LvalueRef::bind(&raw mut l ) , FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool >::new ( | mut s : std_basic_string_view_char__std_char_traits_char__ , | -> bool { unsafe { return   { let _a: std_basic_string_view_char__std_char_traits_char__  = s ; operator_eq_48 ( _a , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, c"a" .as_ptr() ) ;
__v } , ) }   ;
} } ) , ) ;
    libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,   std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(&raw const l ) , )   , ) ;
    object!(
        d,
        std_deque_const_char_ptr__std_allocator_const_char_ptr__,
        |d| {
            temporary!(__tmp_74: [ *const libc::c_char ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_73: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_75: CxxAllocator<*const libc::c_char> = ZeroInitialization::zero_init());
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::constructor_6(
                d,
                ParameterObject::bind(temporary!(
                    __tmp_73 = CxxInitializerList::new(
                        temporary!(__tmp_74 = [c"q".as_ptr(), c"p".as_ptr(),])
                            as *const *const libc::c_char,
                        2
                    )
                )),
                LvalueRef::bind(temporary!(__tmp_75 = CxxAllocator::zero_init())),
            )
        }
    );
    {
        let _first: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::begin_19(LvalueRef::bind(
                &raw mut d,
            ));
        let _last: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::end_22(LvalueRef::bind(
                &raw mut d,
            ));
        sort_83(
            _first,
            _last,
            FnPtr::<
                fn(
                    std_basic_string_view_char__std_char_traits_char__,
                    std_basic_string_view_char__std_char_traits_char__,
                ) -> bool,
            >::new(
                |mut a: std_basic_string_view_char__std_char_traits_char__,
                 mut b: std_basic_string_view_char__std_char_traits_char__|
                 -> bool {
                    unsafe {
                        return libcc2rs::is_lt({
                            let _a: std_basic_string_view_char__std_char_traits_char__ = a;
                            operator_cmp_0(_a, b)
                        });
                    }
                },
            ),
        )
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        *((std_deque_const_char_ptr__std_allocator_const_char_ptr__::operator_index_37(
            LvalueRef::bind(&raw mut d),
            0_usize,
        ))
        .as_ptr() as *mut *const libc::c_char),
    );
    object!(um,  std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  , |um| { temporary!(__tmp_77: [ (Vec<libc::c_char>, i32) ; 1] = ZeroInitialization::zero_init());temporary!(__tmp_76: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_78: Hash = ZeroInitialization::zero_init());temporary!(__tmp_79: std_equal_to_void_ = ZeroInitialization::zero_init());temporary!(__tmp_80: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_13(um, ParameterObject::bind(temporary!(__tmp_76 = CxxInitializerList::new(  temporary!(__tmp_77 = [ ( std::slice::from_raw_parts( c"x" .as_ptr()  , (0..).take_while(|&i| *(c"x" .as_ptr() ).add(i) != 0).count() + 1).to_vec()  ,  1  ) , ] )  as *const (Vec<libc::c_char>, i32)   , 1) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_78 = <Hash >::default() ) ), LvalueRef::bind(temporary!(__tmp_79 = <std_equal_to_void_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_80 = CxxAllocator::zero_init() ) ))  });
    {
        temporary!(__tmp_82: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_81: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   (  * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_81 =   { let __object = &raw mut um . __base ; temporary!(__tmp_82, std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __tmp_82, c"x" .as_ptr() ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_66_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_82 ) , ) }   ) ) ) ) , )   ).1   , )
    };
    object!(ops,  std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  , |ops| { temporary!(__tmp_85: FnPtr<fn(i64 ,) -> i64 > = ZeroInitialization::zero_init());temporary!(__tmp_86: std_negate_int_ = ZeroInitialization::zero_init());temporary!(__tmp_84: [ (Vec<libc::c_char>, std_function_int__int__) ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_83: CxxInitializerList<(Vec<libc::c_char>, std_function_int__int__)> = ZeroInitialization::zero_init());std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::constructor_11(ops, ParameterObject::bind(temporary!(__tmp_83 = CxxInitializerList::new(  temporary!(__tmp_84, {   { temporary!(__tmp_85 = FnPtr::<fn(i64 ,) -> i64 >::new ( | mut x : i64 , | -> i64 { unsafe { return   ( x ) + ( 1_i64 )   ;
} } ) ); pair_construct_84 ( &raw mut (*&raw mut __tmp_84)[0] , & std::mem::transmute(*b"inc\0") , RvalueRef ::bind ( & mut __tmp_85 ) , ) }   ;
  { temporary!(__tmp_86 = <std_negate_int_ >::default() ); pair_construct_85 ( &raw mut (*&raw mut __tmp_84)[1] , & std::mem::transmute(*b"neg\0") , RvalueRef ::bind ( & mut __tmp_86 ) , ) }   ;
} )  as *const (Vec<libc::c_char>, std_function_int__int__)   , 2) )) )  });
    {
        temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,   std_function_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * ((  { temporary!(__tmp_87 = std::slice::from_raw_parts( c"inc" .as_ptr()  , (0..).take_while(|&i| *(c"inc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ :: operator_index_5 ( LvalueRef::bind(&raw mut ops ) , RvalueRef ::bind ( & mut __tmp_87 ) , ) }   ).as_ptr() as *mut std_function_int__int__ ) ) ) , 1 , )   ,   std_function_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * ((  { temporary!(__tmp_88 = std::slice::from_raw_parts( c"neg" .as_ptr()  , (0..).take_while(|&i| *(c"neg" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::at_6 ( LvalueRef::bind(&raw mut ops ) , LvalueRef ::bind ( & mut __tmp_88 ) , ) }   ).as_ptr() as *mut std_function_int__int__ ) ) ) , 2 , )   , )
    };
    let mut byLen: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize> =
        FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>::new(
            |mut s: std_basic_string_view_char__std_char_traits_char__| -> usize {
                unsafe {
                    return std_basic_string_view_char__std_char_traits_char__::size(
                        LvalueRef::bind(&raw const s),
                    );
                }
            },
        );
    object!(w, CxxVector<Vec<libc::c_char>>, |w| {
        temporary!(__tmp_89: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            w,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_89 = [
                        std::slice::from_raw_parts(
                            c"one".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"one".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"three".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"three".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"four".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"four".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_90: std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ = { temporary!(__tmp_91: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ = ZeroInitialization::zero_init());temporary!(__tmp_90 =   { let _r_: *mut CxxVector<Vec<libc::c_char>>  = & mut w ; temporary!(__tmp_91 = std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_callback_styles_cpp_71_16__ref ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_81)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ) , LvalueRef ::bind ( & mut byLen ) , ) ); operator_bitor_74 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_91 ) , ) }   ) } ;
        let mut __begin1 : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ = std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__::begin_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ = std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__::end_8 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_  = & __begin1 ;
            operator_eq_75(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut n : usize =   std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) as usize   ;
                libc::printf(c"%zu ".as_ptr() as *const libc::c_char, n);
            }
            std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc::puts(c"".as_ptr());
    {
        temporary!(__tmp_92: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        libc:: printf ( c"%s\n" .as_ptr() as *const libc::c_char ,   (  * ( Indirection::indirection((temporary!(__tmp_92, std_ranges___max_element_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut max_element_24)) ) , &raw mut __tmp_92 , LvalueRef ::bind ( & mut w ) , <std_ranges_less >::default() , byLen .copy_from() , ) )).bind_lvalue_const()).as_ptr() ) .cast_const()   ).as_ptr()   , )
    };
    0
}
pub unsafe fn heap_rise_86(
    first: ParameterObject<RandomAccessIterator<Person>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Person>,
    mut comp: ByAge,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Person>;
    let value = value.as_ptr() as *mut Person;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(ByAge::operator_call(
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
            let _arg0: *mut Person = &mut (*Subscripting::subscripting(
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
pub unsafe fn push_heap_72(
    first: ParameterObject<RandomAccessIterator<Person>>,
    last: ParameterObject<RandomAccessIterator<Person>>,
    mut comp: ByAge,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Person>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Person>;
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
            Person::constructor_3(RvalueRef::bind(
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr())
            ))
        );
        {
            temporary!(__tmp_93: RandomAccessIterator<Person> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_93,
                    Constructor::construct(&raw mut __tmp_93, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_86(
                    ParameterObject::bind(&mut __tmp_93),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp,
                )
            }
        };
    }
}
pub unsafe fn sort_21(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    {
        temporary!(__tmp_94: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_94,
                Constructor::construct(&raw mut __tmp_94, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_95,
                Constructor::construct(&raw mut __tmp_95, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_87(
                ParameterObject::bind(&mut __tmp_94),
                ParameterObject::bind(&mut __tmp_95),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_22(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    {
        temporary!(__tmp_96: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_97: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_96,
                Constructor::construct(&raw mut __tmp_96, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_97,
                Constructor::construct(&raw mut __tmp_97, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_88(
                ParameterObject::bind(&mut __tmp_96),
                ParameterObject::bind(&mut __tmp_97),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_82(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    {
        temporary!(__tmp_98: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_99: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_98,
                Constructor::construct(&raw mut __tmp_98, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_99,
                Constructor::construct(&raw mut __tmp_99, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_89(
                ParameterObject::bind(&mut __tmp_98),
                ParameterObject::bind(&mut __tmp_99),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn sort_83(
    mut first: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    mut last: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    mut comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    stable_sort_generic_90(first, last, comp.copy_from());
}
pub unsafe fn stable_sort_generic_87(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    {
        temporary!(__tmp_100: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_100,
                Constructor::construct(&raw mut __tmp_100, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_101,
                Constructor::construct(&raw mut __tmp_101, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                 b: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
                 -> bool {
                    let a = a.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    let b = b.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                            LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                        ) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_88(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    {
        temporary!(__tmp_102: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_103: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_102,
                Constructor::construct(&raw mut __tmp_102, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_103,
                Constructor::construct(&raw mut __tmp_103, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                 b: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
                 -> bool {
                    let a = a.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    let b = b.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                            LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                        ) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_89(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    let last = last.as_ptr()
        as *mut RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>;
    {
        temporary!(__tmp_104: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        temporary!(__tmp_105: RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_104,
                Constructor::construct(&raw mut __tmp_104, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_105,
                Constructor::construct(&raw mut __tmp_105, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                 b: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
                 -> bool {
                    let a = a.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    let b = b.as_ptr() as *const std_unique_ptr_Person__std_default_delete_Person__;
                    return (*comp)
                        .spec::<fn(
                            LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                            LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                        ) -> bool>(0)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_generic_90(
    mut first: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    mut last: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    mut comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    {
        temporary!(__tmp_106: std___cpp2rust_deque_iterator_const_char_ptr__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_107: std___cpp2rust_deque_iterator_const_char_ptr__false_ = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(__tmp_106 = first)).bind_parameter_object(),
            (temporary!(__tmp_107 = last)).bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<
                        fn(
                            std_basic_string_view_char__std_char_traits_char__,
                            std_basic_string_view_char__std_char_traits_char__,
                        ) -> bool,
                    > = &mut comp;
                },
                |a: LvalueRef<Const<*const libc::c_char>>,
                 b: LvalueRef<Const<*const libc::c_char>>|
                 -> bool {
                    let a = a.as_ptr() as *const *const libc::c_char;
                    let b = b.as_ptr() as *const *const libc::c_char;
                    return (*comp).call(
                        {
                            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                                ZeroInitialization::zero_init();
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                &raw mut __v,
                                *a,
                            );
                            __v
                        },
                        {
                            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                                ZeroInitialization::zero_init();
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                &raw mut __v,
                                *b,
                            );
                            __v
                        },
                    );
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn type_info_of_52(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_91 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_92);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_92)) = {
        let __p: *mut Node_91 = Box::leak(Box::new(<Node_91>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_92));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_92))).info);
}
pub unsafe fn __normal_iterator_operator_Spaceship_77(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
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
pub unsafe fn allocator_operator_EqualEqual_93(
    _a0: LvalueRef<Const<CxxAllocator<Person>>>,
    _a1: LvalueRef<Const<CxxAllocator<Person>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Person>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Person>;
    return true;
}
pub unsafe fn pair_construct_84(
    __return: *mut (Vec<libc::c_char>, std_function_int__int__),
    first: *const [libc::c_char; 4],
    second: RvalueRef<FnPtr<fn(i64) -> i64>>,
) {
    let second = second.as_ptr() as *mut FnPtr<fn(i64) -> i64>;
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_108 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_108,
                (0..).take_while(|&i| *(__tmp_108).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        std_function_int__int__::constructor_5_1(&raw mut (*__return).1, RvalueRef::bind(second));
    };
    return;
}
pub unsafe fn pair_construct_85(
    __return: *mut (Vec<libc::c_char>, std_function_int__int__),
    first: *const [libc::c_char; 4],
    second: RvalueRef<std_negate_int_>,
) {
    let second = second.as_ptr() as *mut std_negate_int_;
    {
        (&raw mut (*__return).0).write({
            let mut __tmp_109 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_109,
                (0..).take_while(|&i| *(__tmp_109).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        std_function_int__int__::constructor_5_2(&raw mut (*__return).1, RvalueRef::bind(second));
    };
    return;
}
pub unsafe fn basic_string_convert_14(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn char_traits_eq_70(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_69(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_91 {
    pub info: std_type_info,
    pub next: *mut Node_91,
}
static mut first_92: std::cell::LazyCell<*mut Node_91> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, std_function_int__int__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, std_function_int__int__) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_function_int__int__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Hash {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_function_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_function_int__int__::constructor_3(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_function_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_function_int__int__::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl AdditionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type AdditionAssignmentResult = LvalueRef<Self>;
    unsafe fn addition_assignment(
        a: LvalueRef<Self>,
        b: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const isize;
        LvalueRef::bind(
            &mut (*((Self::operator_add_assign(LvalueRef::bind(&raw mut (*a)), (*b) as isize))
                .as_ptr() as *mut Self)),
        )
    }
}
impl SubtractionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubtractionAssignmentResult = LvalueRef<Self>;
    unsafe fn subtraction_assignment(
        a: LvalueRef<Self>,
        b: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const isize;
        LvalueRef::bind(
            &mut (*((Self::operator_sub_assign(LvalueRef::bind(&raw mut (*a)), (*b) as isize))
                .as_ptr() as *mut Self)),
        )
    }
}
impl Addition<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type AdditionResult = Self;
    unsafe fn addition(__return: *mut Self, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const isize;
        __return.write(Self::operator_add(
            LvalueRef::bind(&raw const (*a)),
            (*b) as isize,
        ));
    }
}
impl Subtraction<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubtractionResult = Self;
    unsafe fn subtraction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<isize>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const isize;
        __return.write(Self::operator_sub(
            LvalueRef::bind(&raw const (*a)),
            (*b) as isize,
        ));
    }
}
impl Subtraction<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubtractionResult = isize;
    unsafe fn subtraction(
        __return: *mut isize,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_sub_49(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Subscripting<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubscriptingResult = LvalueRef<*const libc::c_char>;
    unsafe fn subscripting(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<isize>>,
    ) -> LvalueRef<*const libc::c_char> {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const isize;
        LvalueRef::bind(
            &mut (*((Self::operator_index(LvalueRef::bind(&raw const (*a)), (*b) as isize)).as_ptr()
                as *mut *const libc::c_char)),
        )
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Person {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Person::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Person {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Person__std_default_delete_Person__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_Person__std_default_delete_Person__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl PrefixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PrefixDecrementResult = LvalueRef<Self>;
    unsafe fn prefix_decrement(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_dec_9(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PostfixDecrementResult = Self;
    unsafe fn postfix_decrement(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_dec_10(
            LvalueRef::bind(&raw mut (*a)),
            0,
        ));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lt({
            let _a: *const Self = a;
            operator_cmp_51(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type GreaterResult = bool;
    unsafe fn greater(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_gt({
            let _a: *const Self = a;
            operator_cmp_51(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_lteq({
            let _a: *const Self = a;
            operator_cmp_51(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(libcc2rs::is_gteq({
            let _a: *const Self = a;
            operator_cmp_51(LvalueRef::bind(_a), LvalueRef::bind(b))
        }));
    }
}
impl Constructor<()> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_50(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(
            !({
                let _a: *const Self = a;
                operator_eq_50(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Swappable for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type IndirectionResult = LvalueRef<*const libc::c_char>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<*const libc::c_char> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut *const libc::c_char)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_7(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_8(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_const_char_ptr__std_allocator_const_char_ptr__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_const_char_ptr__std_allocator_const_char_ptr__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const begin_1);
    std::cell::LazyCell::force(&*&raw const end_2);
    std::cell::LazyCell::force(&*&raw const size_3);
    std::cell::LazyCell::force(&*&raw const empty_4);
    std::cell::LazyCell::force(&*&raw const data_5);
    std::cell::LazyCell::force(&*&raw const advance_6);
    std::cell::LazyCell::force(&*&raw const next_7);
    std::cell::LazyCell::force(&*&raw const prev_8);
    std::cell::LazyCell::force(&*&raw const sort_23);
    std::cell::LazyCell::force(&*&raw const max_element_24);
    std::cell::LazyCell::force(&*&raw const _S_arity_79);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_80);
    std::cell::LazyCell::force(&*&raw const transform_81);
}
