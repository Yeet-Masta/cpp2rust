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
pub unsafe fn __invoke_0(f: LvalueRef<FnPtr<fn(i32) -> P>>, args: LvalueRef<i32>) -> P {
    let f = f.as_ptr() as *mut FnPtr<fn(i32) -> P>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_1(__return: *mut CxxVector<P>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    {
        (*f).spec::<fn(*mut CxxVector<P>)>(0).call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_2(f: LvalueRef<Const<FnPtr<fn(i32) -> P>>>, args: LvalueRef<i32>) -> P {
    let f = f.as_ptr() as *const FnPtr<fn(i32) -> P>;
    let args = args.as_ptr() as *mut i32;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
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
pub unsafe fn __cpp2rust_apply_3(
    __return: *mut CxxVector<P>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __invoke_1(__return, LvalueRef::bind(f));
    return;
}
pub unsafe fn apply_4(
    __return: *mut CxxVector<P>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __cpp2rust_apply_3(
        __return,
        LvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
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
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_struct_P__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref()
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_struct_P__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<P>,
        t_: LvalueRef<CxxVector<P>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<P>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_struct_P__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref()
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_struct_P__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<P>,
        t_: LvalueRef<CxxVector<P>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<P>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38___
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
pub static mut cbegin_10: std::cell::LazyCell<std_ranges___access__CBegin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CBegin>::default() });
pub static mut cend_11: std::cell::LazyCell<std_ranges___access__CEnd> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CEnd>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
pub static mut advance_12: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ {
    _M_value: FnPtr<fn(i32) -> P>,
}
impl std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> P>::new(|mut x: i32| -> P {
            unsafe {
                return P { a: x };
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> P>>) {
        let t_ = t_.as_ptr() as *mut FnPtr<fn(i32) -> P>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> P>> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> P>>> {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__;
        return LvalueRef::bind(&(*this)._M_value);
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> P > >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> P >  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38___ > , pub _M_arg : FnPtr<fn(i32 ,) -> P > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__  ; let r_ =  r_.as_ptr() as *mut CxxVector<i32>  ; return { temporary!(__tmp_0: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = <std_ranges_views__Transform >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this)._M_args).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P_____ > , pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {
    pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_struct_P______class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__(
        __return: *mut CxxVector<P>,
        self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
    ) {
        let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____  ;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
        let mut forwarder_: FnPtr<Generic> = lambda!(
            Generic,
            {
                let r_ : *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ = r_ ;
            },
            |__return: *mut CxxVector<P>| {
                {
                    temporary!(__tmp_1: std_ranges___detail__To_std_vector_P__std_allocator_P___ = ZeroInitialization::zero_init());
                    std_ranges___detail__To_std_vector_P__std_allocator_P___ :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = <std_ranges___detail__To_std_vector_P__std_allocator_P___ >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , )
                };
                return;
            }
        );
        apply_4(
            __return,
            LvalueRef::bind(&mut forwarder_),
            RvalueRef::bind(&mut (*self__)._M_args),
        );
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P_____
{
    __empty: EmptyObject,
}pub unsafe fn operator_bitor_15 ( r_: LvalueRef<CxxVector<i32> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__{
    let r_ = r_.as_ptr() as *mut CxxVector<i32>;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_16(
    __return: *mut CxxVector<P>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____  ;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____  = self__ ;
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_struct_P______class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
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
    pub unsafe fn operator_call_1_class__lambda_at_ranges_to_of_temporaries_cpp_17_38_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> P > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr() as *mut FnPtr<fn(i32) -> P>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this)._M_r).write(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub __base: EmptyBase<
        std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    >,
    _M_r: *mut CxxVector<i32>,
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_false_
{
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_true_
{
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
pub unsafe fn operator_eq_17(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_18(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
    return {
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn iter_move_20(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
) -> P {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
    {
        return std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_ > , _M_current : RandomAccessIterator<i32> , _M_parent : *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ =  current_.as_ptr() as *mut RandomAccessIterator<i32>  ; Constructor::construct( &raw mut (*this)._M_current , ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> P { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ; return   { let _f: *mut FnPtr<fn(i32 ,) -> P >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> P > ) ) ; let _args: *mut i32  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_0 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ; PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ; let mut tmp_ : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ = ( * this ) .clone() ;
;
;
std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
return tmp_ .clone() ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type DifferenceType = i64 ; type ValueType = P ; type Pointer = () ; type Reference = P ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_cmp_21(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_  ;
    return {
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_19(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_ > , _M_current : RandomAccessIterator<i32> , _M_parent : *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null() ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> P { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_  ; return   { let _f: *const FnPtr<fn(i32 ,) -> P >  = & ( * ((std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> P > ) ) ; let _args: *mut i32  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_2 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ { type DifferenceType = i64 ; type ValueType = P ; type Pointer = () ; type Reference = P ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38___ > , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_fun : std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut fun_: FnPtr<fn(i32 ,) -> P > , ) { (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ; { temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_2, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , &raw mut __tmp_2 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ; { temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_3, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , &raw mut __tmp_3 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} }
pub static mut _S_arity_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_23: std::cell::LazyCell<bool> =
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
    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> P > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__{
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ = r_.as_ptr() as *mut CxxVector<i32>;
        let f_ = f_.as_ptr() as *const FnPtr<fn(i32) -> P>;
        return {
            let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * f_ ) .copy_from() ) ;
            __v
        };
    }
}
pub static mut transform_24: std::cell::LazyCell<std_ranges_views__Transform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Transform>::default() });
pub static mut __toable_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn to_26(
    __return: *mut CxxVector<P>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_4: CxxAllocator<P> = ZeroInitialization::zero_init());
                        {
                            let _first: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_5)) ) , LvalueRef ::bind ( r_ ) , ) ;
                            let _last: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_6)) ) , LvalueRef ::bind ( r_ ) , ) ;
                            temporary!(__tmp_4 = CxxAllocator::zero_init());
                            vector_construct_values_27(
                                __return,
                                _first,
                                _last,
                                LvalueRef::bind(&mut __tmp_4),
                            )
                        }
                    };
                    return;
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
pub struct std_ranges___detail__To_std_vector_P__std_allocator_P___ {
    __empty: EmptyObject,
}
impl std_ranges___detail__To_std_vector_P__std_allocator_P___ {
    pub unsafe fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__(
        this: LvalueRef<Const<Self>>,
        __return: *mut CxxVector<P>,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___detail__To_std_vector_P__std_allocator_P___;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__  ;
        to_26(__return, RvalueRef::bind(r_));
        return;
    }
}
pub unsafe fn to_28()
-> std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {
    return {
        let mut __v: std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____  = ZeroInitialization::zero_init();
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____::constructor_1_1(&raw mut __v, 0 ) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub a: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, CxxVector<i32>, |a| Constructor::construct(
        a,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    object!(v, CxxVector<P>, |v| {
        temporary!(__tmp_7: FnPtr<fn(i32 ,) -> P > = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_5 = {
                    let _r_: *mut CxxVector<i32> = &mut a;
                    temporary!(
                        __tmp_6 = {
                            temporary!(
                                __tmp_7 = FnPtr::<fn(i32) -> P>::new(|mut x: i32| -> P {
                                    unsafe {
                                        return P { a: x };
                                    }
                                })
                            );
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_to_of_temporaries_cpp_17_38_ ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_24)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ) , RvalueRef ::bind ( & mut __tmp_7 ) , )
                        }
                    );
                    operator_bitor_15(LvalueRef::bind(_r_), RvalueRef::bind(&mut __tmp_6))
                }
            );
            temporary!(__tmp_8 = to_28());
            operator_bitor_16(
                v,
                RvalueRef::bind(&mut __tmp_5),
                RvalueRef::bind(&mut __tmp_8),
            )
        }
    });
    libc::printf(
        c"%%d\n".as_ptr() as *const libc::c_char,
        (*(v).element(1_usize)).a,
    );
    0
}
pub unsafe fn __normal_iterator_operator_Spaceship_19(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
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
pub unsafe fn vector_reserve_range_29(
    _a0: LvalueRef<CxxVector<P>>,
    _a1: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    _a2: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    mut _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_ptr() as *mut CxxVector<P>;
    let _a1 =  _a1.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
    let _a2 =  _a2.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  ;
}
pub unsafe fn vector_construct_values_27(
    __return: *mut CxxVector<P>,
    mut first : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_,
    mut last : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_,
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<P>;
    object!(result, CxxVector<P>, |result| Constructor::construct(
        result,
        ((allocator).bind_lvalue_const(),)
    ));
    vector_reserve_range_29(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        InputIteratorTag,
    );
    'loop_: while !({
        let _x_: *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_  = & first ;
        operator_eq_17(LvalueRef::bind(_x_), LvalueRef::bind(&last))
    }) {
        'for_body: {
            &mut *CxxVector::emplace_back((& mut result ).bind_lvalue(), std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ) ;
        }
        std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Swappable for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type IndirectionResult = P ; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> P { let a =  a.as_ptr() as *const Self  ; Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _x_: *const Self  = a ; operator_eq_17 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write ( ! (   { let _x_: *const Self  = a ; operator_eq_17 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) }   ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const begin_5);
    std::cell::LazyCell::force(&*&raw const end_6);
    std::cell::LazyCell::force(&*&raw const size_7);
    std::cell::LazyCell::force(&*&raw const empty_8);
    std::cell::LazyCell::force(&*&raw const data_9);
    std::cell::LazyCell::force(&*&raw const cbegin_10);
    std::cell::LazyCell::force(&*&raw const cend_11);
    std::cell::LazyCell::force(&*&raw const advance_12);
    std::cell::LazyCell::force(&*&raw const prev_13);
    std::cell::LazyCell::force(&*&raw const _S_arity_22);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_23);
    std::cell::LazyCell::force(&*&raw const transform_24);
    std::cell::LazyCell::force(&*&raw const __toable_25);
}
