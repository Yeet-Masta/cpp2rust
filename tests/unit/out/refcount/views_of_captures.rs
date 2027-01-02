extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unreachable_sentinel_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
pub fn __invoke_3(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
    args: RvalueRef<i32>,
) {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: RvalueRef<i32>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
    args: RvalueRef<i32>,
) {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() }).call(__return.clone(), args.read())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: LvalueRef<Const<i32>>) -> i32 {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap_4(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
    pub fn swap_5(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<std_tuple__>>) {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_owning_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_basic_string_char____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_vector_int____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_iota_view_int__int_::begin(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_iota_view_int__int_::begin(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_char_::begin_5(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_char_::begin_6(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin_9 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin_11 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
        t_: LvalueRef<CxxVector<CxxVector<i32>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_int_::begin_5(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_int_::begin_6(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_owning_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_basic_string_char____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_vector_int____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_iota_view_int__int_::end_9(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_iota_view_int__int_::end_9(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_char_::end_7(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::end_10 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_char_::end_8(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end_10 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::end_10 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_owning_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end_12 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
        t_: LvalueRef<CxxVector<CxxVector<i32>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_int_::end_7(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_int_::end_8(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
impl std_ranges___access__Data {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return t_.decay();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_9: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_10: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_11: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_12: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_13: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_tuple____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_int__int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CBegin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CEnd {}
thread_local!(
    pub static cbegin_14: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
thread_local!(
    pub static cend_15: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_16: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_17: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __cpp2rust_construct_18(
    object: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_19((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_20(
    object: LvalueRef<RandomAccessIterator<i8>>,
    args: RvalueRef<RandomAccessIterator<i8>>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_21((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_22(object: LvalueRef<Ptr<i8>>, args: RvalueRef<Ptr<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_23((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_24(
    object: LvalueRef<RandomAccessIterator<i32>>,
    args: RvalueRef<RandomAccessIterator<i32>>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_25((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_26(object: LvalueRef<Ptr<i32>>) {
    let object = object.as_pointer();
    {
        construct_at_27((object).clone())
    };
}
pub fn __cpp2rust_construct_28(object: LvalueRef<Ptr<i32>>, args: RvalueRef<Ptr<i32>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_29((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_30(
    object: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_31((object).clone(), LvalueRef::bind((args).clone()))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
impl std_optional__lambda_at_views_of_captures_cpp_15_65__ {
    pub fn constructor_6_1(this: Ptr<Self>, value: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>) {
        let value = value.as_pointer();
        std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_::constructor_2_1(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , RvalueRef::bind((value ).clone() )) ;
    }
}
thread_local!(
    static trivial__34: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(48)]
pub struct std_optional__lambda_at_views_of_captures_cpp_15_65__ {
    #[offset(0)]
    #[byte_size(48)]
    pub __base: std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_,
}
impl std_optional__lambda_at_views_of_captures_cpp_15_65__ {
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_optional__lambda_at_views_of_captures_cpp_15_65__>>,
    ) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_::constructor_1(field_ptr!(this, __base)) ;
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_const_class__lambda_at_views_of_captures_cpp_15_65__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_32::value_(field_ptr!(field_ptr!(other , __base) , anon_32) ) ).clone() ) , )
            };
        }
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_optional__lambda_at_views_of_captures_cpp_15_65__>,
    ) {
        let other = other.as_pointer();
        std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_::constructor_1(field_ptr!(this, __base)) ;
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_32::value_(field_ptr!(field_ptr!(other , __base) , anon_32) ) ).clone() ) , )
            };
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
            ));
        }
    }
    pub fn operator_deref_24(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
        );
    }
    pub fn operator_deref_25(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
        );
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(field!(this, __base), has_value_).read();
    }
    pub fn emplace_18_const_class__lambda_at_views_of_captures_cpp_15_65__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
    ) -> LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(
                this.clone(),
            ))
        };
        {
            std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_const_class__lambda_at_views_of_captures_cpp_15_65__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (args ).clone() ) , )
        };
        return LvalueRef::bind(
            (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
        );
    }
    pub fn emplace_18_class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    ) -> LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(
                this.clone(),
            ))
        };
        {
            std_optional__lambda_at_views_of_captures_cpp_15_65__::construct_47_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
        };
        return LvalueRef::bind(
            (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
        );
    }
    fn construct_47_class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Self>,
        args: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_18(
                LvalueRef::bind(
                    (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_47_const_class__lambda_at_views_of_captures_cpp_15_65__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_30(
                LvalueRef::bind(
                    (anon_32::value_(field_ptr!(field_ptr!(this, __base), anon_32))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_true_ {}
impl std_cpp2rust_optional_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_35: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
impl std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_t,
        args: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    ) {
        let args = args.as_pointer();
        field!(this, anon_32).write({
            let __u: Value<anon_32> =
                Rc::new(RefCell::new(<anon_32 as ZeroInitialization>::zero_init()));
            anon_32::value_(__u.as_pointer()).write((*args.upgrade().deref()).move_from());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(true);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct anon_32 {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(40)]
    pub value_: FnPtr<fn(Ptr<Vec<i8>>, i32)>,
}
impl anon_32 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_32 {
    fn default() -> Self {
        <anon_32 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_ {
    #[offset(0)]
    #[byte_size(40)]
    pub anon_32: anon_32,
    #[offset(40)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_32).write({
            let __u: Value<anon_32> =
                Rc::new(RefCell::new(<anon_32 as ZeroInitialization>::zero_init()));
            anon_32::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible
    for std_cpp2rust_optional_storage__lambda_at_views_of_captures_cpp_15_65___false_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_32::value_(field_ptr!(this, anon_32))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_32)));
    }
}
impl std_optional__lambda_at_views_of_captures_cpp_15_65__ {}
thread_local!(
    pub static variant_npos_41: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) ) ;
} }
thread_local!(
    static __trivial_42: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_45: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_48: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_51: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_54: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn valueless_by_exception ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   ( field!(field!(this , __base), __index).read() as i32 ) == ( ( (18446744073709551615 as usize ) as u8 ) as i32 )   ;
} pub fn index ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return if   { std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::valueless_by_exception ( LvalueRef::bind(this.clone()) , ) }   {  18446744073709551615 as usize   } else {   field!(field!(this , __base), __index).read() as usize   } ;
} pub fn emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<i8> >, ) -> LvalueRef<RandomAccessIterator<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{   { std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (  { __cpp2rust_alternative_57 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) ;
} pub fn emplace_12_0_char_ptr_0 ( this: LvalueRef<Self> , args: RvalueRef<Ptr< i8 > >, ) -> LvalueRef<Ptr< i8 > > { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{   { std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_0_char_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (  { __cpp2rust_alternative_58 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) ;
} fn __construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<i8> >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_20 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_57 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   1_u64 as u8   ) ;
} fn __construct_19_0_char_ptr ( this: LvalueRef<Self> , args: RvalueRef<Ptr< i8 > >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_22 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_58 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   0_u64 as u8   ) ;
} }
impl std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) ) ;
} }
thread_local!(
    static __trivial_59: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_60: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_61: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_62: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_63: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn valueless_by_exception ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   ( field!(field!(this , __base), __index).read() as i32 ) == ( ( (18446744073709551615 as usize ) as u8 ) as i32 )   ;
} pub fn index ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return if   { std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::valueless_by_exception ( LvalueRef::bind(this.clone()) , ) }   {  18446744073709551615 as usize   } else {   field!(field!(this , __base), __index).read() as usize   } ;
} pub fn emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<i8> >, ) -> LvalueRef<RandomAccessIterator<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{   { std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (  { __cpp2rust_alternative_64 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) ;
} pub fn emplace_12_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<i8> >, ) -> LvalueRef<RandomAccessIterator<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{   { std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::__construct_19_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (  { __cpp2rust_alternative_65 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) ;
} fn __construct_19_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<i8> >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_20 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_64 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   1_u64 as u8   ) ;
} fn __construct_19_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( this: LvalueRef<Self> , args: RvalueRef<RandomAccessIterator<i8> >, ) { let this = this.as_pointer(); let args = args.as_pointer(); ;
;
{ } ( { __cpp2rust_construct_20 ( LvalueRef ::bind ( (  { __cpp2rust_alternative_65 ( LvalueRef ::bind ( field_ptr!(field_ptr!(this , __base) , __all) ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
field!(field!(this , __base), __index) .write(   0_u64 as u8   ) ;
} }
impl
    std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) ) ;
    }
}
thread_local!(
    static __trivial_66: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_69: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_72: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_75: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_78: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl
    std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::valueless_by_exception ( LvalueRef::bind(this.clone()) , )
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn emplace_12_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0(
        this: LvalueRef<Self>,
        args: RvalueRef<RandomAccessIterator<i32>>,
    ) -> LvalueRef<RandomAccessIterator<i32>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__construct_19_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_0_0(this: LvalueRef<Self>) -> LvalueRef<Ptr<i32>> {
        let this = this.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__construct_19_0 ( LvalueRef::bind(this.clone()) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_0_int_ptr_0(
        this: LvalueRef<Self>,
        args: RvalueRef<Ptr<i32>>,
    ) -> LvalueRef<Ptr<i32>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__reset ( LvalueRef::bind(field_ptr!(this , __base) ) , )
            };
            {
                std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::__construct_19_0_int_ptr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Self>,
        args: RvalueRef<RandomAccessIterator<i32>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_24(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
        ({
            __cpp2rust_construct_26(LvalueRef::bind(
                ({
                    __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer(),
            ))
        });
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_0_int_ptr(this: LvalueRef<Self>, args: RvalueRef<Ptr<i32>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_28(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
}
impl std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) ) ;
} }
thread_local!(
    static __trivial_83: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_85: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_87: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_89: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_91: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) ) ;
} }
thread_local!(
    static __trivial_93: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_95: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_97: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_99: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_101: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2_1(field_ptr!(this, __base), in_place_index_1 .with(|rc| *rc.borrow()) ) ;
} }
thread_local!(
    static __trivial_103: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copies_105: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_107: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_109: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_111: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
thread_local!(
    pub static variant_size_v_113: Value<usize> = Rc::new(RefCell::new((2 as u64) as usize));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_115: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_117: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_118: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_119: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_made_first_120: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_124: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_128: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_129: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_133: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (8usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_44: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_43: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_68: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_67: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_84: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_94: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_104: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____> = Rc::new(RefCell::new(<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(__u.as_pointer()).write( Ptr::<i8>::null() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<Ptr< i8 > >, ) { let args = args.as_pointer(); this.write({ let __u: Value<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____> = Rc::new(RefCell::new(<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_3(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<RandomAccessIterator<i8> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init()); std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] #[array_len(8)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<Ptr< i8 > > { this.reinterpret_cast() } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { field_ptr!(this, rest) } }
impl std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<RandomAccessIterator<i8> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init()); Constructor::construct( std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(this.clone()) , (((args ).clone()).bind_rvalue(),)) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: RandomAccessIterator<i8>,
}
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<RandomAccessIterator<i8> > { field_ptr!(this, first) } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_ > { this.reinterpret_cast() } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true_ {}
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____> = Rc::new(RefCell::new(<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(__u.as_pointer()).write( RandomAccessIterator::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<RandomAccessIterator<i8> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init()); Constructor::construct( std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(this.clone()) , (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_3(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<RandomAccessIterator<i8> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init()); std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] #[array_len(8)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(8)] pub first : RandomAccessIterator<i8> , #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[object] __active: ::libcc2rs::ActiveMember, }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<RandomAccessIterator<i8> > { this.set_active_member(|u| &u.__active, 1); field_ptr!(this, first) } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { this.set_active_member(|u| &u.__active, 2); field_ptr!(this, rest) } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____> = Rc::new(RefCell::new(<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(__u.as_pointer()).write( Ptr::<i32>::null() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn construct_2(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<Ptr< i32 > >, ) { let args = args.as_pointer(); this.write({ let __u: Value<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____> = Rc::new(RefCell::new(<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn construct_3(this: Ptr<Self>, mut _a0 : std_in_place_index_t_1_ , args: RvalueRef<RandomAccessIterator<i32> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ as ZeroInitialization>::zero_init()); std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::rest(this.clone()), in_place_index_1 .with(|rc| *rc.borrow()) , RvalueRef::bind((args ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(8)] #[array_len(8)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<Ptr< i32 > > { this.reinterpret_cast() } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > { field_ptr!(this, rest) } }
impl std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , args: RvalueRef<RandomAccessIterator<i32> >, ) { let args = args.as_pointer(); this.write(<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ as ZeroInitialization>::zero_init()); Constructor::construct( std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(this.clone()) , (((args ).clone()).bind_rvalue(),)) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: RandomAccessIterator<i32>,
}
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<RandomAccessIterator<i32> > { field_ptr!(this, first) } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_ > { this.reinterpret_cast() } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
impl std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____> = Rc::new(RefCell::new(<std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(__u.as_pointer()).write( Ptr::<i8>::null() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] #[array_len(8)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<Ptr< i8 > > { this.reinterpret_cast() } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { field_ptr!(this, rest) } }
impl std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____> = Rc::new(RefCell::new(<std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(__u.as_pointer()).write( RandomAccessIterator::default() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] #[array_len(8)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(8)] pub first : RandomAccessIterator<i8> , #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[object] __active: ::libcc2rs::ActiveMember, }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<RandomAccessIterator<i8> > { this.set_active_member(|u| &u.__active, 1); field_ptr!(this, first) } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { this.set_active_member(|u| &u.__active, 2); field_ptr!(this, rest) } }
impl std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn construct_1(this: Ptr<Self>, mut _a0 : std_in_place_index_t_0_ , ) { this.write({ let __u: Value<std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____> = Rc::new(RefCell::new(<std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(__u.as_pointer()).write( Ptr::<i32>::null() ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(8)] #[array_len(8)] __bytes: Box<[u8]>, #[object] #[offset(0)] #[byte_size(8)] pub rest : std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub fn none(this: Ptr<Self>) -> Ptr<i8 > { this.reinterpret_cast() } pub fn first(this: Ptr<Self>) -> Ptr<Ptr< i32 > > { this.reinterpret_cast() } pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > { field_ptr!(this, rest) } }
impl std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { }
pub fn __cpp2rust_alternative_57(
    all: LvalueRef<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_172 ( LvalueRef ::bind ( (std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_172(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_58(
    all: LvalueRef<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<Ptr<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_173(
    all: LvalueRef<Const<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<Ptr<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_174(
    all: LvalueRef<Const<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_175 ( LvalueRef ::bind ( (std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_175(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_64(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_172 ( LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_65(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_176(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_177(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_175 ( LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_178 ( LvalueRef ::bind ( (std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::rest(all .clone()) ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_178(
    all: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_82(
    all: LvalueRef<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_179(
    all: LvalueRef<Const<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (  { __cpp2rust_alternative_180 ( LvalueRef ::bind ( (std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::rest(all .clone()) ).clone() ) , ) }   ).const_cast() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_180(
    all: LvalueRef<Const<std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_181(
    all: LvalueRef<Const<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<Ptr<i32>>> {
    let all = all.const_cast();
    {
        return LvalueRef ::bind ( (std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::first(all .clone()) ).clone() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, __all), index ) ;
field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __all : std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(8)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
} }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, __all), index ) ;
field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __all : std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(8)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
} }
impl std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(field_ptr!(this, __all), index ) ;
field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(8)] pub __all : std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , #[offset(8)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , __index) .write(   (18446744073709551615 as usize ) as u8   ) ;
} }
impl std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, __all), index ) ;
field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __all : std___cpp2rust_union_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(8)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_true__const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, __all), index ) ;
field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __all : std___cpp2rust_union_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(8)] pub __index : u8 , }
impl std___cpp2rust_variant_storage_true____gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { }
impl std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_ , ) { std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(field_ptr!(this, __all), index ) ;
field!(this, __index).write(  0_u64 as u8   ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(8)] pub __all : std___cpp2rust_union_true__const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , #[offset(8)] pub __index : u8 , }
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
pub fn get_182(
    v: LvalueRef<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<Ptr<i8>> {
    let v = v.as_pointer();
    if ({
        std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_58(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_183(
    v: LvalueRef<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let v = v.as_pointer();
    if ({
        std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_57(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_184(
    v: LvalueRef<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let v = v.as_pointer();
    if ({
        std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_65(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_185(
    v: LvalueRef<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let v = v.as_pointer();
    if ({
        std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_64(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_186(
    v: LvalueRef<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<Ptr<i32>> {
    let v = v.as_pointer();
    if ({
        std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_187(
    v: LvalueRef<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let v = v.as_pointer();
    if ({
        std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
pub fn get_188(
    v: LvalueRef<Const<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<Ptr<i8>>> {
    let v = v.const_cast();
    if ({
        std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_173(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_189(
    v: LvalueRef<Const<std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let v = v.const_cast();
    if ({
        std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_174(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_190(
    v: LvalueRef<Const<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let v = v.const_cast();
    if ({
        std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_176(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_191(
    v: LvalueRef<Const<std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let v = v.const_cast();
    if ({
        std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_177(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_192(
    v: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<Ptr<i32>>> {
    let v = v.const_cast();
    if ({
        std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (0_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_181(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn get_193(
    v: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let v = v.const_cast();
    if ({
        std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((v ).clone()) , )
    }) != (1_u64 as usize)
    {
        std::process::abort();
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_179(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .const_cast(),
    );
}
pub fn __cpp2rust_variant_equal_194(
    a: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if ({
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((a ).clone()) , )
        }) != (0_u64 as usize)
        {
            return {
                __cpp2rust_variant_equal_195(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            };
        }
    }
    return {
        ({ get_192(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read()
    } == {
        ({ get_192(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read()
    };
}
pub fn __cpp2rust_variant_equal_195(
    a: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return Cpp17EqualityComparable::is_equal(
        (({ get_193(LvalueRef::bind((a).clone())) }).const_cast()).bind_lvalue_const(),
        (({ get_193(LvalueRef::bind((b).clone())) }).const_cast()).bind_lvalue_const(),
    );
}
pub fn operator_eq_196(
    a: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if {
        {
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((a ).clone()) , )
        }
    } != {
        {
            std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind((b ).clone()) , )
        }
    } {
        return false;
    }
    return ({
        std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::valueless_by_exception ( LvalueRef::bind((a ).clone()) , )
    }) || ({
        __cpp2rust_variant_equal_194(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__
{
    #[offset(0)]
    #[byte_size(8)]
    pub _M_f: Ptr<FnPtr<Generic>>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2
{
    #[offset(0)]
    #[byte_size(8)]
    pub _M_f: Ptr<FnPtr<Generic>>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Vec<i8>>,
}
impl std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { { std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ { value : Ptr::<Vec<i8>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { #[offset(0)] #[byte_size(8)] pub value : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > , }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { value : Ptr::<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { #[offset(0)] #[byte_size(8)] pub value : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > , }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { value : Ptr::<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______
{
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<RandomAccessIterator<CxxVector<i32>>>,
}
impl std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { { std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { value : Ptr::<RandomAccessIterator<CxxVector<i32>>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false__ref ( this: LvalueRef<Self> , f : std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__ , arg: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>, ) { let this = this.as_pointer(); let arg = arg.const_cast(); let f : Value<std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__ >  = Rc::new(RefCell::new(f)) ;
let __rhs = { let __p = Ptr::alloc(<Vec<i8>  as ZeroInitialization>::zero_init());   { ({ ( *{ (*f.borrow()) . _M_f .clone() }.upgrade().deref()  ).clone() }) .spec::<fn(Ptr< Vec<i8> > ,LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,)>(0) .call ( __p.clone() , LvalueRef ::bind ( (arg ).clone() ) , ) }   ;
__p } ;
field!(field!(this , _M_payload), value) .write( __rhs ) ;
field!(this , _M_engaged) .write( true ) ;
} pub fn _M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false__ref ( this: LvalueRef<Self> , f : std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2 , arg: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>, ) { let this = this.as_pointer(); let arg = arg.const_cast(); let f : Value<std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2 >  = Rc::new(RefCell::new(f)) ;
let __rhs = { let __p = Ptr::alloc(<Vec<i8>  as ZeroInitialization>::zero_init());   { ({ ( *{ (*f.borrow()) . _M_f .clone() }.upgrade().deref()  ).clone() }) .spec::<fn(Ptr< Vec<i8> > ,LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,)>(0) .call ( __p.clone() , LvalueRef ::bind ( (arg ).clone() ) , ) }   ;
__p } ;
field!(field!(this , _M_payload), value) .write( __rhs ) ;
field!(this , _M_engaged) .write( true ) ;
} }
impl Default for std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { { std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ { _M_payload : <std___cpp2rust_optional_storage_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { { std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { _M_payload : <std___cpp2rust_optional_storage___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_get(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(field!(this, _M_payload), _M_payload), value).cloned(),
        );
    }
    pub fn _M_reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(field!(field!(this, _M_payload), _M_payload), value).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        field!(field!(field!(this, _M_payload), _M_payload), value).write(Ptr::<Vec<i8>>::null());
        field!(field!(this, _M_payload), _M_engaged).write(false);
    }
}
impl Destructible
    for std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(field!(field!(this, _M_payload), _M_payload), value).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn default() -> Self {
        {
            std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ { _M_payload : <std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ , }
impl std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { { std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ , }
impl std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { { std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , }
impl std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { { std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { _M_payload : <std___cpp2rust_optional_payload___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box_std_tuple___ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: std_tuple__,
}
impl std_ranges___detail___box_std_tuple___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write(*t_.upgrade().deref());
    }
}
impl Default for std_ranges___detail___box_std_tuple___ {
    fn default() -> Self {
        {
            std_ranges___detail___box_std_tuple___ {
                _M_value: <std_tuple__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(48)]
pub struct std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    #[offset(0)]
    #[byte_size(48)]
    pub __base: std_optional__lambda_at_views_of_captures_cpp_15_65__,
}
impl std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>>,
    ) {
        let _a0 = _a0.const_cast();
        std_optional__lambda_at_views_of_captures_cpp_15_65__::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>,
    ) {
        let _a0 = _a0.as_pointer();
        std_optional__lambda_at_views_of_captures_cpp_15_65__::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_12_1(this: Ptr<Self>, __a0: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>) {
        let __a0 = __a0.as_pointer();
        std_optional__lambda_at_views_of_captures_cpp_15_65__::constructor_6_1(
            field_ptr!(this, __base),
            RvalueRef::bind((__a0).clone()),
        );
    }
}
impl CopyAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        that_: LvalueRef<Const<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__> {
        let this = this.as_pointer();
        let that_ = that_.const_cast();
        if this != ((that_).clone()) {
            if {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::to_bool(LvalueRef::bind(
                    field_ptr!(that_, __base),
                ))
            } {
                {
                    std_optional__lambda_at_views_of_captures_cpp_15_65__::emplace_18_const_class__lambda_at_views_of_captures_cpp_15_65__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (  { std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_24 ( LvalueRef::bind(field_ptr!(that_ , __base) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ {
    fn move_assign(
        this: LvalueRef<Self>,
        that_: RvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__> {
        let this = this.as_pointer();
        let that_ = that_.as_pointer();
        if this != ((that_).clone()) {
            if {
                std_optional__lambda_at_views_of_captures_cpp_15_65__::to_bool(LvalueRef::bind(
                    field_ptr!(that_, __base),
                ))
            } {
                {
                    std_optional__lambda_at_views_of_captures_cpp_15_65__::emplace_18_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( (  { std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_25 ( LvalueRef::bind(field_ptr!(that_ , __base) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_optional__lambda_at_views_of_captures_cpp_15_65__::reset(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box_char_ {
    #[offset(0)]
    _M_value: i8,
}
impl std_ranges___detail___box_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i8>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write(t_.read());
    }
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return field_ptr!(this, _M_value);
    }
    pub fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ptr!(this, _M_value);
    }
}
impl Default for std_ranges___detail___box_char_ {
    fn default() -> Self {
        { std_ranges___detail___box_char_ { _M_value: 0_i8 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    #[offset(0)]
    #[byte_size(16)]
    pub _M_value: FnPtr<fn(Ptr<Vec<i8>>, i32)>,
}
impl std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, _M_value));
    }
}
impl CopyAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        that_: LvalueRef<Const<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__>>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__> {
        let this = this.as_pointer();
        let that_ = that_.const_cast();
        const _: () = assert!(true, "is_nothrow_copy_constructible_v<_Tp>");;
        if this != ((that_).clone()) {
            {
                construct_at_197 (  field_ptr!(this , _M_value)   , LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_13 ( LvalueRef::bind((that_ ).clone()) , ) }   ).const_cast() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ {
    fn move_assign(
        this: LvalueRef<Self>,
        that_: RvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__> {
        let this = this.as_pointer();
        let that_ = that_.as_pointer();
        const _: () = assert!(true, "is_nothrow_move_constructible_v<_Tp>");;
        if this != ((that_).clone()) {
            {
                construct_at_198 (  field_ptr!(this , _M_value)   , RvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_12 ( LvalueRef::bind((that_ ).clone()) , ) }   ).as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges___detail___box_int_ {
    #[offset(0)]
    _M_value: i32,
}
impl std_ranges___detail___box_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i32>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write(t_.read());
    }
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return field_ptr!(this, _M_value);
    }
    pub fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field_ptr!(this, _M_value);
    }
}
impl Default for std_ranges___detail___box_int_ {
    fn default() -> Self {
        { std_ranges___detail___box_int_ { _M_value: 0_i32 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(40)]
    _M_value: (Value<Vec<i8>>, Value<i32>),
}
impl std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_value).write(( Rc::new(RefCell::new(vec![0])), Rc::new(RefCell::new(0_i32)), ) ); } pub  fn constructor_3(this: Ptr<Self>, t_: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let t_ = t_.as_pointer(); Constructor::construct( field_ptr!(this, _M_value) , (((t_ ).clone()).bind_rvalue(),)) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); Constructor::construct( field_ptr!(this, _M_value) , ((field_ptr!(_a0 , _M_value) ).bind_rvalue(),)) ;
} pub fn operator_arrow_16 ( this: LvalueRef<Self> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.as_pointer(); return  field_ptr!(this , _M_value)   ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut i: i32| -> i32 {
            {
                return i + 1;
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_single_view_std_tuple___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_std_tuple____,
    #[offset(0)]
    #[byte_size(1)]
    _M_value: std_ranges___detail___box_std_tuple___,
}
impl std_ranges_single_view_std_tuple___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default());
        std_ranges___detail___box_std_tuple___::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((t_).clone()),
        );
    }
}
impl Default for std_ranges_single_view_std_tuple___ {
    fn default() -> Self {
        {
            std_ranges_single_view_std_tuple___ {
                __base: <std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default(),
                _M_value: <std_ranges___detail___box_std_tuple___>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_single_view_char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_char__,
    #[offset(0)]
    #[byte_size(1)]
    _M_value: std_ranges___detail___box_char_,
}
impl std_ranges_single_view_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i8>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_char__>::default());
        std_ranges___detail___box_char_::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((t_).clone()),
        );
    }
    pub fn begin_5(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return { std_ranges_single_view_char_::data_10(LvalueRef::bind(this.clone())) };
    }
    pub fn begin_6(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return { std_ranges_single_view_char_::data_11(LvalueRef::bind(this.clone())) };
    }
    pub fn end_7(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return ({ std_ranges_single_view_char_::data_10(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn end_8(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return ({ std_ranges_single_view_char_::data_11(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn data_10(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_ranges___detail___box_char_::operator_arrow_16(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
    pub fn data_11(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ranges___detail___box_char_::operator_arrow_17(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
}
impl Default for std_ranges_single_view_char_ {
    fn default() -> Self {
        {
            std_ranges_single_view_char_ {
                __base: <std_ranges_view_interface_std_ranges_single_view_char__>::default(),
                _M_value: <std_ranges___detail___box_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_single_view_int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_int__,
    #[offset(0)]
    #[byte_size(4)]
    _M_value: std_ranges___detail___box_int_,
}
impl std_ranges_single_view_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i32>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_int__>::default());
        std_ranges___detail___box_int_::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((t_).clone()),
        );
    }
    pub fn begin_5(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return { std_ranges_single_view_int_::data_10(LvalueRef::bind(this.clone())) };
    }
    pub fn begin_6(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return { std_ranges_single_view_int_::data_11(LvalueRef::bind(this.clone())) };
    }
    pub fn end_7(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({ std_ranges_single_view_int_::data_10(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn end_8(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({ std_ranges_single_view_int_::data_11(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn data_10(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_ranges___detail___box_int_::operator_arrow_16(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
    pub fn data_11(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_ranges___detail___box_int_::operator_arrow_17(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
}
impl Default for std_ranges_single_view_int_ {
    fn default() -> Self {
        {
            std_ranges_single_view_int_ {
                __base: <std_ranges_view_interface_std_ranges_single_view_int__>::default(),
                _M_value: <std_ranges___detail___box_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , #[offset(0)] #[byte_size(40)] _M_value : std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , }
impl std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() ); std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1(field_ptr!(this, _M_value)) ;
} pub  fn constructor_3(this: Ptr<Self>, t_: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let t_ = t_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() ); std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_3(field_ptr!(this, _M_value), RvalueRef::bind((t_ ).clone() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.as_pointer(); return   { std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::data_10 ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn end_7 ( this: LvalueRef<Self> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.as_pointer(); return ( { std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::data_10 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( 1 ) as isize ) ;
} pub fn data_10 ( this: LvalueRef<Self> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.as_pointer(); return   { std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::operator_arrow_16 ( LvalueRef::bind(field_ptr!(this , _M_value) ) , ) }   ;
} pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges___detail___box_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_6(field_ptr!(this, _M_value), RvalueRef::bind(field_ptr!(_a0 , _M_value) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_iota_view_int__int___Sentinel {
    #[offset(0)]
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_int__int___Sentinel {
    fn default() -> Self {
        { std_ranges_iota_view_int__int___Sentinel { _M_bound: 0_i32 } }
    }
}
pub fn operator_eq_199(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_value).read() } == { field!(y_, _M_value).read() };
}
pub fn operator_cmp_200(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_value).read()),
        &(field!(y_, _M_value).read()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_iota_view_int__int___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_int_,
    #[offset(0)]
    _M_value: i32,
}
impl std_ranges_iota_view_int__int___Iterator {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value_: i32) {
        field!(this, __base).write(<std_ranges___detail___iota_view_iter_cat_int_>::default());
        field!(this, _M_value).write(value_);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, _M_value).read();
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_pointer();
        field!(this, _M_value).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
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
        {
            std_ranges_iota_view_int__int___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_int_>::default(),
                _M_value: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_int__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_iota_view_int__int__,
    #[offset(0)]
    _M_value: i32,
    #[offset(4)]
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: i32, mut bound_: i32) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_iota_view_int__int__>::default());
        field!(this, _M_value).write(value_);
        field!(this, _M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_value).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Default for std_ranges_iota_view_int__int_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_int__int_ {
                __base: <std_ranges_view_interface_std_ranges_iota_view_int__int__>::default(),
                _M_value: 0_i32,
                _M_bound: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Single {}
impl std_ranges_views__Single {
    pub fn operator_call_1_class_std_tuple__(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<std_tuple__>,
    ) -> std_ranges_single_view_std_tuple___ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        return {
            let __v: Value<std_ranges_single_view_std_tuple___> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_single_view_std_tuple___::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((e_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i8>,
    ) -> std_ranges_single_view_char_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        return {
            let __v: Value<std_ranges_single_view_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_single_view_char_::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((e_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
    ) -> std_ranges_single_view_int_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        return {
            let __v: Value<std_ranges_single_view_int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_single_view_int_::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((e_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_struct_std_pair_class_std_basic_string_char___int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
        e_: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
    ) {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_3(__return.clone(), RvalueRef::bind((e_ ).clone() )) ;
        return;
    }
}
thread_local!(
    pub static single_201: Value<std_ranges_views__Single> =
        Rc::new(RefCell::new(<std_ranges_views__Single>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Iota {}
impl std_ranges_views__Iota {
    pub fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
        f_: RvalueRef<i32>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        let f_ = f_.as_pointer();
        return {
            let __v: Value<std_ranges_iota_view_int__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int_::constructor_3(__v.as_pointer(), e_.read(), f_.read());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static iota_202: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false____0_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false____0_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int________0_
{}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(40)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65___ , #[offset(0)] #[byte_size(40)] pub _M_arg : FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_arg).write((*_a0.upgrade().deref()) . _M_arg .move_from() ); } pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__Transform__class__lambda_at_views_of_captures_cpp_15_65___class_std_ranges_iota_view_int__int_ ( __return: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ > , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >, r_: RvalueRef<std_ranges_iota_view_int__int_ >, ) { let self__ = self__.as_pointer(); let r_ = r_.as_pointer(); { temporary!(__tmp_0: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Transform :: operator_call_1_class_std_ranges_iota_view_int__int__class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , RvalueRef ::bind ( field_ptr!(self__ , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i8>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char__ , #[offset(0)] pub _M_arg : i8 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {
    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_1: Value<std_ranges_views__JoinWith > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_views__JoinWith :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___const_char_ref ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<std_ranges_views__JoinWith >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , )
        };
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65___ , #[offset(0)] #[byte_size(16)] pub _M_arg : FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { pub fn operator_call_2_class_std_ranges_iota_view_int__int_ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_iota_view_int__int_ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_2: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_views__Transform :: operator_call_1_class_std_ranges_iota_view_int__int__const_class__lambda_at_views_of_captures_cpp_20_65__ref ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) }   } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<Vec<i8> >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() ); field!(this, _M_arg).write(arg_.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(0)] #[byte_size(32)] pub _M_arg : Vec<i8> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_arg).write(field!(_a0, _M_arg).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__JoinWith__class_std_basic_string_char____class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__ ( __return: Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) { let self__ = self__.as_pointer(); let r_ = r_.as_pointer(); { temporary!(__tmp_3: Value<std_ranges_views__JoinWith > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__JoinWith :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(<std_ranges_views__JoinWith >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , RvalueRef ::bind ( field_ref!(self__ , _M_arg).as_pointer() ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {
    pub fn operator_call_2_class_std_vector_class_std_vector_int____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<CxxVector<i32>> >, ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_4: Value<std_ranges_views__JoinWith > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__JoinWith :: operator_call_1_class_std_vector_class_std_vector_int____ref_const_int_ref ( LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(<std_ranges_views__JoinWith >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , )
            }
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .copy_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { pub fn operator_call_2_class_std_ranges_single_view_int_ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_single_view_int_ >, ) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_5: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_views__Transform :: operator_call_1_class_std_ranges_single_view_int__const_class__lambda_at_views_of_captures_cpp_31_12__ref ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) }   } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12___
{}
pub fn operator_bitor_207(
    __return: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__Transform__class__lambda_at_views_of_captures_cpp_15_65___class_std_ranges_iota_view_int__int_ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_208(
    __return: Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}pub fn operator_bitor_209 ( r_: RvalueRef<std_ranges_iota_view_int__int_ >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ :: operator_call_2_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind((self__ ).clone()) , RvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_210(
    __return: Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges_views__JoinWith__class_std_basic_string_char____class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}pub fn operator_bitor_211 ( r_: LvalueRef<CxxVector<CxxVector<i32>> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ >, ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_212(
    r_: RvalueRef<std_ranges_single_view_int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ >,
) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__
{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ :: operator_call_2_class_std_ranges_single_view_int_ ( LvalueRef::bind((self__ ).clone()) , RvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub fn operator_call_1_class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ >,
        args_: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    ) {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__::constructor_1_1(__return.clone(), 0 , RvalueRef::bind((args_ ).clone() )) ;
        return;
    }    pub fn operator_call_1_class__lambda_at_views_of_captures_cpp_20_65_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class__lambda_at_views_of_captures_cpp_31_12__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__::constructor_1_1(__v.as_pointer(), 0 , LvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ {
    pub fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i8>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
        args_: RvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__return.clone(), 0 , RvalueRef::bind((args_ ).clone() )) ;
        return;
    }
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ { }
impl std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ { pub  fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<CxxVector<i32>> >, ) { let t_ = t_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() ); field!(this, _M_r).write( (t_ ).clone()  ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , #[offset(0)] #[byte_size(8)] _M_r : Ptr< CxxVector<CxxVector<i32>> > , }
impl std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ { pub fn begin ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<CxxVector<i32>> > , ) { let this = this.const_cast(); std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( field!(this , _M_r).cloned() ) , ) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<CxxVector<i32>> > , ) { let this = this.const_cast(); std_ranges___access__End :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( field!(this , _M_r).cloned() ) , ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(0)] #[byte_size(32)] _M_r : Vec<i8> , }
impl std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        field!(this, _M_r).write(vec![0]);
    }
    pub fn constructor_2(this: Ptr<Self>, t_: RvalueRef<Vec<i8>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        field!(this, _M_r).write(t_.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, _M_r).write(field!(_a0, _M_r).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn begin_9(this: LvalueRef<Self>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.as_pointer();
        std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(begin_9.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ref!(this, _M_r).as_pointer()),
        );
        return;
    }
    pub fn end_10(this: LvalueRef<Self>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.as_pointer();
        std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(end_10.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ref!(this, _M_r).as_pointer()),
        );
        return;
    }
    pub fn begin_11(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_const_class_std_basic_string_char__ref(
            LvalueRef::bind(begin_9.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ref!(this, _M_r).as_pointer()),
        );
        return;
    }
    pub fn end_12(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_const_class_std_basic_string_char__ref(
            LvalueRef::bind(end_10.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ref!(this, _M_r).as_pointer()),
        );
        return;
    }
}
thread_local!(
    pub static _S_has_simple_call_op_213: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__All {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_,
}
impl std_ranges_views__All {
    pub fn _S_noexcept_1_class_std_ranges_iota_view_int__int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_basic_string_char_() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_vector_class_std_vector_int____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_single_view_int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return *r_.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_5(__return.clone(), RvalueRef::bind((r_ ).clone() )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65__ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return (*r_.upgrade().deref()).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
        r_: RvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__return.clone(), RvalueRef::bind((r_ ).clone() )) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_vector_class_std_vector_int____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<CxxVector<i32>> >, ) -> std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_single_view_int_>,
    ) -> std_ranges_single_view_int_ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return *r_.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static all_214: Value<std_ranges_views__All> =
        Rc::new(RefCell::new(<std_ranges_views__All>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { __base : <std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() );   { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
} pub fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( (  { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
} pub fn _M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false_ ( this: LvalueRef<Self> , i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let i_ = i_.const_cast();   { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { } , | __return: Ptr< Vec<i8> > , x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>, | { let x_ = x_.const_cast(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ :: operator_deref ( LvalueRef::bind((x_ ).clone()) , __return.clone() , ) ;
return ;
;
} ) )) ;
;
;
  { std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false__ref ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , _M_payload) ) , std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__ { _M_f : f_ .as_pointer() , } , LvalueRef ::bind ( (i_ ).clone() ) , ) }   ;
return LvalueRef ::bind ( (  { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
} pub fn _M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false_ ( this: LvalueRef<Self> , i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let i_ = i_.const_cast();   { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { } , | __return: Ptr< Vec<i8> > , x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>, | { let x_ = x_.const_cast(); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ :: operator_deref ( LvalueRef::bind((x_ ).clone()) , __return.clone() , ) ;
return ;
;
} ) )) ;
;
;
  { std___cpp2rust_optional_payload_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_apply_2_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17__const_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false__ref ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , _M_payload) ) , std__Optional_func__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_1498_17___2 { _M_f : f_ .as_pointer() , } , LvalueRef ::bind ( (i_ ).clone() ) , ) }   ;
return LvalueRef ::bind ( (  { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if   ((other_ ).clone()) != this   {   { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let other_ = other_.as_pointer();   { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ { __base : <std__Optional_base_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { __base : <std__Optional_base_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ , }
impl std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn default() -> Self { { std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { __base : <std__Optional_base___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___non_propagating_cache_std_vector_int__std_allocator_int___ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_false_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Sentinel_true_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
pub fn operator_eq_215(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_199(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn operator_cmp_216(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_200(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_217(
    __return: Ptr<Vec<i8>>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >>,
) {
    let i_ = i_.const_cast();
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , __return.clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ , #[offset(0)] #[byte_size(4)] _M_current : std_ranges_iota_view_int__int___Iterator , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ > , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ > , mut current_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ >::default() ); field!(this, _M_current).write(current_ ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , ) { let this = this.const_cast(); { temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >  = (  { std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_25 ( LvalueRef::bind(field_ptr!(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) , __base) ) , ) }   ).as_pointer() ; temporary!(__tmp_6 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_3 ( __return.clone() , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , ) }   } ;
return ;
;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > { let this = this.as_pointer(); std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = () ; type Reference = Vec<i8> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { __base : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_false_ >::default() , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__>::null() , } } } }
pub fn operator_cmp_218(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_200(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_219(
    __return: Ptr<Vec<i8>>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >>,
) {
    let i_ = i_.const_cast();
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , __return.clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ , #[offset(0)] #[byte_size(4)] _M_current : std_ranges_iota_view_int__int___Iterator , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ > , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ > , mut current_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ >::default() ); field!(this, _M_current).write(current_ ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , ) { let this = this.const_cast(); { temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >  = (  { std_optional__lambda_at_views_of_captures_cpp_15_65__ :: operator_deref_24 ( LvalueRef::bind(field_ptr!(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) , __base) ) , ) }   ).const_cast() ; temporary!(__tmp_7 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_4 ( __return.clone() , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , ) }   } ;
return ;
;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = () ; type Reference = Vec<i8> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { __base : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65_____iter_cat_true_ >::default() , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65___ , #[offset(0)] #[byte_size(8)] _M_base : std_ranges_iota_view_int__int_ , #[offset(8)] #[byte_size(48)] _M_fun : std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_iota_view_int__int_ , fun_: FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> , ) { let fun_ : Value<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65___ >::default() ); field!(this, _M_base).write(base_ ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__::constructor_12_1(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { let this = this.const_cast(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_10 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ { let this = this.const_cast(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); field!(this, _M_base).write(field!(_a0, _M_base).read() ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__::constructor_2(field_ptr!(this, _M_fun), LvalueRef::bind(field_ptr!(_a0 , _M_fun) )) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base  } ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_15_65__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(field_ptr!(_a0 , _M_fun) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_false_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Sentinel_true_ { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , } } } }
pub fn operator_eq_220(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_199(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn operator_cmp_221(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_200(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_222(
    __return: Ptr<Vec<i8>>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >>,
) {
    let i_ = i_.const_cast();
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , __return.clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ , #[offset(0)] #[byte_size(4)] _M_current : std_ranges_iota_view_int__int___Iterator , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ > , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ > , mut current_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ >::default() ); field!(this, _M_current).write(current_ ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , ) { let this = this.const_cast(); { temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >  = (  { std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).as_pointer() ; temporary!(__tmp_8 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_5 ( __return.clone() , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , ) }   } ;
return ;
;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > { let this = this.as_pointer(); std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = () ; type Reference = Vec<i8> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { __base : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_false_ >::default() , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__>::null() , } } } }
pub fn operator_cmp_223(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_200(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_224(
    __return: Ptr<Vec<i8>>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >>,
) {
    let i_ = i_.const_cast();
    {
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , __return.clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ , #[offset(0)] #[byte_size(4)] _M_current : std_ranges_iota_view_int__int___Iterator , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ > , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ > , mut current_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ >::default() ); field!(this, _M_current).write(current_ ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , ) { let this = this.const_cast(); { temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >  = (  { std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).const_cast() ; temporary!(__tmp_9 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_6 ( __return.clone() , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , ) }   } ;
return ;
;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = () ; type Reference = Vec<i8> ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { __base : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65_____iter_cat_true_ >::default() , _M_current : <std_ranges_iota_view_int__int___Iterator >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65___ , #[offset(0)] #[byte_size(8)] _M_base : std_ranges_iota_view_int__int_ , #[offset(8)] #[byte_size(16)] _M_fun : std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__ , }
impl std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_iota_view_int__int_ , fun_: FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> , ) { let fun_ : Value<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65___ >::default() ); field!(this, _M_base).write(base_ ); std_ranges___detail___box__lambda_at_views_of_captures_cpp_20_65__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { let this = this.const_cast(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_10 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ { let this = this.const_cast(); return { let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: Ptr<i32>,
}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_false_ { _M_end : Ptr::<i32>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: Ptr<i32>,
}
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Sentinel_true_ { _M_end : Ptr::<i32>::null() , } } } }
pub fn operator_cmp_225(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_current).cloned()),
        &(field!(y_, _M_current).cloned()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : Ptr< i32 > , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ > , }
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ > , mut current_: Ptr< i32 > , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ >::default() ); field!(this, _M_current).write((current_ ).clone() ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return   { __invoke_7 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( field!(this , _M_current).cloned() ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ { __base : <std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_false_ >::default() , _M_current : Ptr::<i32>::null() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__>::null() , } } } }
pub fn operator_cmp_226(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_current).cloned()),
        &(field!(y_, _M_current).cloned()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : Ptr< i32 > , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ > , }
impl std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return   { __invoke_8 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( field!(this , _M_current).cloned() ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_true_ { __base : <std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12_____iter_cat_true_ >::default() , _M_current : Ptr::<i32>::null() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12___ , #[offset(0)] #[byte_size(4)] _M_base : std_ranges_single_view_int_ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__ , }
impl
    std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__
{
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12___ >::default() );
        field!(this, _M_base).write(<std_ranges_single_view_int_>::default());
        std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__::constructor_1(
            field_ptr!(this, _M_fun),
        );
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base_: std_ranges_single_view_int_,
        fun_: FnPtr<fn(i32) -> i32>,
    ) {
        let fun_: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(fun_));
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12___ >::default() );
        field!(this, _M_base).write(base_);
        std_ranges___detail___box__lambda_at_views_of_captures_cpp_31_12__::constructor_3(
            field_ptr!(this, _M_fun),
            RvalueRef::bind(fun_.as_pointer()),
        );
    }    pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_{
        let this = this.as_pointer();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static _S_arity_227: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_228: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Transform {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_,
}
impl std_ranges_views__Transform {
    pub fn operator_call_1_class_std_ranges_iota_view_int__int__class__lambda_at_views_of_captures_cpp_15_65_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        f_: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.as_pointer();
        std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_2(__return.clone(), {  *r_.upgrade().deref()   }, { (*f_.upgrade().deref()) .move_from()  }) ;
        return;
    }    pub fn operator_call_1_class_std_ranges_iota_view_int__int__const_class__lambda_at_views_of_captures_cpp_20_65__ref ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_iota_view_int__int_ >, f_: LvalueRef<Const<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> >>, ) -> std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__::constructor_2(__v.as_pointer(), {  *r_.upgrade().deref()   }, { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class_std_ranges_single_view_int__const_class__lambda_at_views_of_captures_cpp_31_12__ref ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_single_view_int_ >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> i32 > >>, ) -> std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__::constructor_2(__v.as_pointer(), {  *r_.upgrade().deref()   }, { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static transform_229: Value<std_ranges_views__Transform> =
        Rc::new(RefCell::new(<std_ranges_views__Transform>::default()));
);
pub fn __as_lvalue_230(t_: LvalueRef<CxxVector<i32>>) -> LvalueRef<CxxVector<i32>> {
    let t_ = t_.as_pointer();
    return LvalueRef::bind((t_).clone());
}
thread_local!(
    pub static _S_arity_231: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_232: Value<bool> =
        Rc::new(RefCell::new((true) || ((false) && (true))));
);
thread_local!(
    pub static _S_has_simple_extra_args_234: Value<bool> =
        Rc::new(RefCell::new((false) || ((false) && (true))));
);
thread_local!(
    pub static _S_has_simple_extra_args_236: Value<bool> =
        Rc::new(RefCell::new((true) || ((false) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__LazySplit {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_,
}
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ { pub  fn constructor_3_1(this: Ptr<Self>, r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >, e_: i8 , ) { let r_ = r_.as_pointer(); let e_ : Value<i8 >  = Rc::new(RefCell::new(e_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char___ >::default() ); std_ranges_views__All :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65__ ( LvalueRef::bind(all_214.with(|v| v.as_pointer()) ) , field_ptr!(this, _M_base) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
field!(this, _M_outer_it).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false____0_ >::default() ); field!(this, _M_inner).write(<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, _M_pattern).write(  { std_ranges_views__Single :: operator_call_1_char ( LvalueRef::bind(single_201.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( e_ .as_pointer() ) , ) }   ); } }
thread_local!(
    static _S_ref_is_glvalue_238: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static _S_ref_is_glvalue_240: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_false_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_true_
{}
thread_local!(
    static _S_ref_is_glvalue_241: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ > , #[offset(8)] #[byte_size(16)] _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , #[offset(24)] #[byte_size(16)] _M_inner_it : std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ { fn _M_get_outer_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > { let this = this.as_pointer(); { return LvalueRef ::bind ( field_ptr!(this , _M_outer_it) ) ;
} panic!("ub: non-void function does not return a value") } fn _M_get_outer_2 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >> { let this = this.const_cast(); { return LvalueRef ::bind ( field_ptr!(this , _M_outer_it) ) ;
} panic!("ub: non-void function does not return a value") }  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >, mut outer_: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , ) { let parent_ = parent_.as_pointer(); field!(this, __base).write(<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_false_ >::default() ); field!(this, _M_parent).write( (parent_ ).clone()  ); field!(this, _M_outer_it).write((outer_ ).clone() ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, _M_inner_it)) ;
if { temporary!(__tmp_10: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { let _x_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >  = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ; temporary!(__tmp_10 = Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) }   ))); operator_eq_215 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( __tmp_10.as_pointer() ) , ) }   ) } { let inner_ : Ptr< Vec<i8> > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_update_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_11, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_11.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , ) }   } ;
  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn _M_update_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let outer_ : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ return LvalueRef ::bind ( (  { std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65____Iterator_false_ ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_inner) ) , LvalueRef ::bind ( (outer_ ).clone() ) , ) }   ).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } fn _M_get_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); { return LvalueRef ::bind ( (  { std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_8 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_inner) ) , ) }   ).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } fn _M_satisfy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while true { if   ( { std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { if  {  (  { get_182 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer().read()   } != {   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_pattern) ) , ) }    }  { break ;
} let inner_ : Ptr< Vec<i8> > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_update_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_12: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_12, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_12.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } ;
} else { let inner_ : Ptr< Vec<i8> > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
if { temporary!(__tmp_13: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));NotEqualComparable::is_not_equal(((  { get_183 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_13, std_ranges___access__End :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_13.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) )).bind_lvalue_const()) } { break ;
} if { temporary!(__tmp_14: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _x_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >  = (  { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind((  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ; temporary!(__tmp_14 = Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) }   ))); operator_eq_215 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( __tmp_14.as_pointer() ) , ) }   } { { } break ;
} { temporary!(__tmp_15: Value<Ptr< i8 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_15 = Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_pattern) ) , ) }   ))); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_0_char_ptr_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) }   } ;
} } } fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_false_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__>::null() ); field!(this, _M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >::default() ); std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, _M_inner_it)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i8 > { let this = this.const_cast(); if   ( { std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { return LvalueRef ::bind (  (  { get_188 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).const_cast().read()  ) ;
} else { return LvalueRef ::bind ( (Indirection::indirection(((  { get_189 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).const_cast() ).bind_lvalue_const())).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } pub fn operator_inc_12 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ > { let this = this.as_pointer(); if   ( { std_variant_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { (  { get_182 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); }) ;
} else { PrefixIncrement::prefix_increment(((  { get_183 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue()).as_pointer() ;
} ( { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static _S_ref_is_glvalue_242: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ > , #[offset(8)] #[byte_size(16)] _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ , #[offset(24)] #[byte_size(16)] _M_inner_it : std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_true_ { fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char_____iter_cat_true_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__>::null() ); field!(this, _M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >::default() ); std_variant_const_char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, _M_inner_it)) ;
} }
pub fn operator_eq_243(
    x_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_215 ( LvalueRef ::bind ( (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::_M_get_outer_2 ( LvalueRef::bind((x_ ).clone()) , ) }   ).const_cast() ) , LvalueRef ::bind ( field_ptr!(y_ , _M_end) ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { #[offset(0)] #[byte_size(16)] _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ {  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >, ) { let parent_ = parent_.as_pointer(); field!(this, _M_end).write(  { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(parent_ , _M_base) ) , ) }   ); } pub  fn constructor_2(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { fn default() -> Self { { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { #[offset(0)] #[byte_size(16)] _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { pub  fn constructor_2(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { fn default() -> Self { { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_true_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_true_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char___ , #[offset(0)] #[byte_size(56)] pub _M_base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ , #[offset(0)] #[byte_size(1)] _M_outer_it : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false____0_ , #[offset(56)] #[byte_size(16)] _M_inner : std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(72)] #[byte_size(1)] _M_pattern : std_ranges_single_view_char_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ { pub fn begin_6 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ { let this = this.as_pointer(); { let mut use_const_ : bool = ( false ) && ( false ) && ( false ) ;
;
;
return { let __v: Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ { let this = this.as_pointer(); let mut use_const_ : bool = ( false ) && ( false ) ;
;
;
{ return { let __v: Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_4(field_ptr!(this, _M_base), LvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_outer_it).write(field!(_a0, _M_outer_it).read() ); std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, _M_inner), LvalueRef::bind(field_ptr!(_a0 , _M_inner) )) ;
field!(this, _M_pattern).write(field!(_a0, _M_pattern).read() ); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_outer_it).write({ (*_a0.upgrade().deref()) . _M_outer_it  } ); std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(field_ptr!(this, _M_inner), RvalueRef::bind(field_ptr!(_a0 , _M_inner) )) ;
field!(this, _M_pattern).write({ (*_a0.upgrade().deref()) . _M_pattern  } ); } }
thread_local!(
    static _S_ref_is_glvalue_244: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static _S_ref_is_glvalue_245: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_false_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_true_
{}
thread_local!(
    static _S_ref_is_glvalue_246: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , #[offset(8)] #[byte_size(16)] _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , #[offset(24)] #[byte_size(16)] _M_inner_it : std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ { fn _M_get_outer_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > { let this = this.as_pointer(); { return LvalueRef ::bind ( field_ptr!(this , _M_outer_it) ) ;
} panic!("ub: non-void function does not return a value") } fn _M_get_outer_2 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >> { let this = this.const_cast(); { return LvalueRef ::bind ( field_ptr!(this , _M_outer_it) ) ;
} panic!("ub: non-void function does not return a value") }  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, mut outer_: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , ) { let parent_ = parent_.as_pointer(); field!(this, __base).write(<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_false_ >::default() ); field!(this, _M_parent).write( (parent_ ).clone()  ); field!(this, _M_outer_it).write((outer_ ).clone() ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, _M_inner_it)) ;
if { temporary!(__tmp_16: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { let _x_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >  = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ; temporary!(__tmp_16 = Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) }   ))); operator_eq_220 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , ) }   ) } { let inner_ : Ptr< Vec<i8> > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_update_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_17: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_17, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_17.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , ) }   } ;
  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn _M_update_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let outer_ : Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ return LvalueRef ::bind ( (  { std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::_M_emplace_deref_10_struct_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65____Iterator_false_ ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_inner) ) , LvalueRef ::bind ( (outer_ ).clone() ) , ) }   ).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } fn _M_get_inner ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); { return LvalueRef ::bind ( (  { std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_8 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_inner) ) , ) }   ).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } fn _M_satisfy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while true { if   ( { std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { if { temporary!(__tmp_18: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));NotEqualComparable::is_not_equal(((  { get_184 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_18, std_ranges___access__End :: operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_18.as_pointer() , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_pattern) ) , ) )).bind_lvalue_const()) } { break ;
} let inner_ : Ptr< Vec<i8> > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_update_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_19: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_19, std_ranges___access__Begin :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_19.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , ) }   } ;
} else { let inner_ : Ptr< Vec<i8> > = (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
if { temporary!(__tmp_20: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));NotEqualComparable::is_not_equal(((  { get_185 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_20, std_ranges___access__End :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_20.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) )).bind_lvalue_const()) } { break ;
} if { temporary!(__tmp_21: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _x_: Ptr< std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >  = (  { std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind((  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ; temporary!(__tmp_21 = Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) }   ))); operator_eq_220 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( __tmp_21.as_pointer() ) , ) }   } { { } break ;
} { temporary!(__tmp_22: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_22, std_ranges___access__Begin :: operator_call_2_class_std_ranges_owning_view_class_std_basic_string_char____ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_22.as_pointer() , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_pattern) ) , ) ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::emplace_12_0_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_22.as_pointer() ) , ) }   } ;
} } } fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_false_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ); field!(this, _M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >::default() ); std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, _M_inner_it)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i8 > { let this = this.const_cast(); if   ( { std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { return LvalueRef ::bind ( (Indirection::indirection(((  { get_190 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).const_cast() ).bind_lvalue_const())).as_pointer() ) ;
} else { return LvalueRef ::bind ( (Indirection::indirection(((  { get_191 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).const_cast() ).bind_lvalue_const())).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } pub fn operator_inc_12 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ > { let this = this.as_pointer(); if   ( { std_variant___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { PrefixIncrement::prefix_increment(((  { get_184 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue()).as_pointer() ;
} else { PrefixIncrement::prefix_increment(((  { get_185 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue()).as_pointer() ;
} ( { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static _S_ref_is_glvalue_247: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , #[offset(8)] #[byte_size(16)] _M_outer_it : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ , #[offset(24)] #[byte_size(16)] _M_inner_it : std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_true_ { fn _S_iter_concept ( ) -> InputIteratorTag { { { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char______iter_cat_true_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ); field!(this, _M_outer_it).write(<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >::default() ); std_variant___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_1(field_ptr!(this, _M_inner_it)) ;
} }
pub fn operator_eq_248(
    x_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_220 ( LvalueRef ::bind ( (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::_M_get_outer_2 ( LvalueRef::bind((x_ ).clone()) , ) }   ).const_cast() ) , LvalueRef ::bind ( field_ptr!(y_ , _M_end) ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { #[offset(0)] #[byte_size(16)] _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ {  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let parent_ = parent_.as_pointer(); field!(this, _M_end).write(  { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(parent_ , _M_base) ) , ) }   ); } pub  fn constructor_2(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { fn default() -> Self { { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { #[offset(0)] #[byte_size(16)] _M_end : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { pub  fn constructor_2(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { fn default() -> Self { { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_true_ { _M_end : <std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_true_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(72)]
pub struct std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(0)] #[byte_size(24)] pub _M_base : std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , #[offset(0)] #[byte_size(1)] _M_outer_it : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false____0_ , #[offset(24)] #[byte_size(16)] _M_inner : std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(40)] #[byte_size(32)] _M_pattern : std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , }
impl std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ , pattern_: ParameterObject<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let pattern_ = pattern_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() ); field!(this, _M_base).write((base_ ).clone() ); field!(this, _M_outer_it).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false____0_ >::default() ); field!(this, _M_inner).write(<std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(field_ptr!(this, _M_pattern), RvalueRef::bind((pattern_ ).clone() )) ;
} pub fn begin_6 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ { let this = this.as_pointer(); { let mut use_const_ : bool = ( false ) && ( false ) && ( false ) ;
;
;
return { let __v: Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ { let this = this.as_pointer(); let mut use_const_ : bool = ( false ) && ( false ) ;
;
;
{ return { let __v: Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_outer_it).write({ (*_a0.upgrade().deref()) . _M_outer_it  } ); std_ranges___detail___non_propagating_cache_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(field_ptr!(this, _M_inner), RvalueRef::bind(field_ptr!(_a0 , _M_inner) )) ;
std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3(field_ptr!(this, _M_pattern), RvalueRef::bind(field_ptr!(_a0 , _M_pattern) )) ;
} }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ { pub  fn constructor_3_1(this: Ptr<Self>, r_: LvalueRef<CxxVector<CxxVector<i32>> >, e_: i32 , ) { let r_ = r_.as_pointer(); let e_ : Value<i32 >  = Rc::new(RefCell::new(e_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int___ >::default() ); field!(this, _M_base).write(  { std_ranges_views__All :: operator_call_2_class_std_vector_class_std_vector_int____ref ( LvalueRef::bind(all_214.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) }   ); field!(this, _M_outer_it).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int________0_ >::default() ); field!(this, _M_inner).write(<std_ranges___detail___non_propagating_cache_std_vector_int__std_allocator_int___ref_ >::default() ); field!(this, _M_pattern).write(  { std_ranges_views__Single :: operator_call_1_int ( LvalueRef::bind(single_201.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( e_ .as_pointer() ) , ) }   ); } }
thread_local!(
    static _S_ref_is_glvalue_249: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static _S_ref_is_glvalue_251: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_
{}
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_ { fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_
{}
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_ { fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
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
thread_local!(
    static _S_ref_is_glvalue_252: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn operator_eq_253(
    x_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return (Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_outer_it)).bind_lvalue_const(),
        (field_ptr!(y_, _M_outer_it)).bind_lvalue_const(),
    )) && ({
        operator_eq_196(
            LvalueRef::bind(field_ptr!(x_, _M_inner_it)),
            LvalueRef::bind(field_ptr!(y_, _M_inner_it)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ > , #[offset(8)] #[byte_size(8)] _M_outer_it : RandomAccessIterator<CxxVector<i32>> , #[offset(16)] #[byte_size(16)] _M_inner_it : std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { fn _M_get_outer_1 ( this: LvalueRef<Self> , ) -> LvalueRef<RandomAccessIterator<CxxVector<i32>> > { let this = this.as_pointer(); { return LvalueRef ::bind ( field_ptr!(this , _M_outer_it) ) ;
} panic!("ub: non-void function does not return a value") }  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ >, outer_: ParameterObject<RandomAccessIterator<CxxVector<i32>> >, ) { let outer_ = outer_.as_pointer(); let parent_ = parent_.as_pointer(); field!(this, __base).write(<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_ >::default() ); field!(this, _M_parent).write( (parent_ ).clone()  ); Constructor::construct( field_ptr!(this, _M_outer_it) , (((outer_ ).clone()).bind_rvalue(),)) ;
std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(field_ptr!(this, _M_inner_it)) ;
if { temporary!(__tmp_23: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));NotEqualComparable::is_not_equal(((  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_23, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_23.as_pointer() , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) )).bind_lvalue_const()) } { let inner_ : Ptr< CxxVector<i32> > = (  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_update_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_24, std_ranges___access__Begin :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_24.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , ) }   } ;
  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn _M_update_inner ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32> > { let this = this.as_pointer(); let outer_ : Ptr< RandomAccessIterator<CxxVector<i32>> > = (  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ return LvalueRef ::bind ( (  { __as_lvalue_230 ( LvalueRef ::bind ( (Indirection::indirection(((outer_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } fn _M_get_inner ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<i32> > { let this = this.as_pointer(); { return LvalueRef ::bind ( (  { __as_lvalue_230 ( LvalueRef ::bind ( (Indirection::indirection(((  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ).bind_lvalue_const())).as_pointer() ) , ) }   ).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } fn _M_satisfy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while true { if   ( { std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { if  {  (  { get_186 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer().read()   } != {   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_pattern) ) , ) }    }  { break ;
} let inner_ : Ptr< CxxVector<i32> > = (  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_update_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_25, std_ranges___access__Begin :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_25.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , ) }   } ;
} else { let inner_ : Ptr< CxxVector<i32> > = (  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_inner ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
if { temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));NotEqualComparable::is_not_equal(((  { get_187 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_26, std_ranges___access__End :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_26.as_pointer() , LvalueRef ::bind ( (inner_ ).clone() ) , ) )).bind_lvalue_const()) } { break ;
} if { temporary!(__tmp_27: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Cpp17EqualityComparable::is_equal((PrefixIncrement::prefix_increment(((  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_get_outer_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ).bind_lvalue()).as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_27, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_27.as_pointer() , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) )).bind_lvalue_const()) } { {   { std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_0_0 ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) }   ;
} break ;
} { temporary!(__tmp_28: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = field_ptr!(this , _M_inner_it) ; temporary!(__tmp_28 = Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_pattern) ) , ) }   ))); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::emplace_12_0_int_ptr_0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_28.as_pointer() ) , ) }   } ;
} } } fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_false_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__>::null() ); field!(this, _M_outer_it).write(RandomAccessIterator::default() ); std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(field_ptr!(this, _M_inner_it)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); if   ( { std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { return LvalueRef ::bind (  (  { get_192 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).const_cast().read()  ) ;
} else { return LvalueRef ::bind ( (Indirection::indirection(((  { get_193 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).const_cast() ).bind_lvalue_const())).as_pointer() ) ;
} panic!("ub: non-void function does not return a value") } pub fn operator_inc_12 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ > { let this = this.as_pointer(); if   ( { std_variant_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::index ( LvalueRef::bind(field_ptr!(this , _M_inner_it) ) , ) } ) == 0_usize   { (  { get_186 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); }) ;
} else { PrefixIncrement::prefix_increment(((  { get_187 ( LvalueRef ::bind ( field_ptr!(this , _M_inner_it) ) , ) }   ).as_pointer() ).bind_lvalue()).as_pointer() ;
} ( { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
thread_local!(
    static _S_ref_is_glvalue_254: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ > , #[offset(8)] #[byte_size(8)] _M_outer_it : RandomAccessIterator<CxxVector<i32>> , #[offset(16)] #[byte_size(16)] _M_inner_it : std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ , }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_true_ { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int_____iter_cat_true_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__>::null() ); field!(this, _M_outer_it).write(RandomAccessIterator::default() ); std_variant_const_int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(field_ptr!(this, _M_inner_it)) ;
} }
impl IteratorTraits for std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(1)] _M_outer_it : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int________0_ , #[offset(8)] #[byte_size(1)] _M_inner : std_ranges___detail___non_propagating_cache_std_vector_int__std_allocator_int___ref_ , #[offset(12)] #[byte_size(4)] _M_pattern : std_ranges_single_view_int_ , }
impl std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ { pub fn begin_6 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { let this = this.as_pointer(); { let mut use_const_ : bool = ( true ) && ( true ) && ( false ) ;
;
;
{ temporary!(__tmp_29: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ), ParameterObject::bind(temporary!(__tmp_29, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(begin_9.with(|v| v.as_pointer()) ) , __tmp_29.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ { let this = this.as_pointer(); let mut use_const_ : bool = ( true ) && ( false ) ;
;
;
{ { temporary!(__tmp_30: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ), ParameterObject::bind(temporary!(__tmp_30, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_vector_int______ref ( LvalueRef::bind(end_10.with(|v| v.as_pointer()) ) , __tmp_30.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } }
thread_local!(
    pub static _S_arity_255: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_256: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static _S_has_simple_extra_args_257: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_has_simple_extra_args_258: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__JoinWith {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_,
}
impl std_ranges_views__JoinWith {
    pub fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_15_65___const_char_ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ >,
        f_: LvalueRef<Const<i8>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__::constructor_3_1(__return.clone(), RvalueRef::bind((r_ ).clone() ),  f_.read()  ) ;
        return;
    }
    pub fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_iota_view_int__int___class__lambda_at_views_of_captures_cpp_20_65___class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ >,
        f_: RvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.as_pointer();
        {
            temporary!(__tmp_31: Value<std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__return.clone(), { ( *r_.upgrade().deref()  ).clone()  }, ParameterObject::bind(temporary!(__tmp_31, std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(__tmp_31.as_pointer(), RvalueRef::bind((f_ ).clone() )) )) )
        };
        return;
    }    pub fn operator_call_1_class_std_vector_class_std_vector_int____ref_const_int_ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<CxxVector<i32>> >, f_: LvalueRef<Const<i32 >>, ) -> std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__::constructor_3_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() ),  f_.read()  ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static join_with_259: Value<std_ranges_views__JoinWith> =
        Rc::new(RefCell::new(<std_ranges_views__JoinWith>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let k: Value<i32> = Rc::new(RefCell::new(2));
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<std_ranges_iota_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_15_65__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__ > = temporary!(__tmp_32,   { temporary!(__tmp_33,   { temporary!(__tmp_34 = Rc::new(RefCell::new(  { temporary!(__tmp_35 = Rc::new(RefCell::new(1 ))); temporary!(__tmp_36 = Rc::new(RefCell::new(4 ))); std_ranges_views__Iota :: operator_call_2_int_int ( LvalueRef::bind(iota_202.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }   ))); temporary!(__tmp_37,   { let __object = field_ptr!(transform_229.with(|v| v.as_pointer()) , __base) ; temporary!(__tmp_38 = Rc::new(RefCell::new(lambda! ( { let s : Value<Vec<i8> > = Rc::new(RefCell::new((  *s.borrow()    ).clone())) ;
let k : Value<i32 > = Rc::new(RefCell::new( *k.borrow()  )) ;
} , | __return: Ptr< Vec<i8> > , mut i : i32 , | { __return .write ( { temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s =  { ( *s.borrow()  ).clone() } ; __s.append_chars(( *temporary!(__tmp_39 = Rc::new(RefCell::new(i32::format_into( {   i * (*k.borrow())    } , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()  ).chars()); __s} } ) ;
return ;
;
} ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_views_of_captures_cpp_15_65_ ( LvalueRef::bind(__object) , __tmp_37.as_pointer() , RvalueRef ::bind ( __tmp_38.as_pointer() ) , ) }   ); operator_bitor_207 ( __tmp_33.as_pointer() , RvalueRef ::bind ( __tmp_34.as_pointer() ) , RvalueRef ::bind ( __tmp_37.as_pointer() ) , ) }   ); temporary!(__tmp_40 = Rc::new(RefCell::new(  { temporary!(__tmp_41 = Rc::new(RefCell::new(  ',' as i8   ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ :: operator_call_1_char ( LvalueRef::bind(field_ptr!(join_with_259.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , ) }   ))); operator_bitor_208 ( __tmp_32.as_pointer() , RvalueRef ::bind ( __tmp_33.as_pointer() ) , RvalueRef ::bind ( __tmp_40.as_pointer() ) , ) }   ) ;
        let __begin1 : Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__::begin_6 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Sentinel_false_ > = Rc::new(RefCell::new(  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char__::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_243(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut ch : i8 =  (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer().read()  ;
                printf!(b"%c", ch as i32);
            }
            std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____std_ranges_single_view_char____Iterator_false_ :: operator_inc_12 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    {
        temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<std_ranges_iota_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<FnPtr<fn(Ptr< Vec<i8> > ,i32 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_20_65__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = temporary!(__tmp_42,   { temporary!(__tmp_43 = Rc::new(RefCell::new(  { temporary!(__tmp_44 = Rc::new(RefCell::new(  { temporary!(__tmp_45 = Rc::new(RefCell::new(1 ))); temporary!(__tmp_46 = Rc::new(RefCell::new(4 ))); std_ranges_views__Iota :: operator_call_2_int_int ( LvalueRef::bind(iota_202.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_45.as_pointer() ) , RvalueRef ::bind ( __tmp_46.as_pointer() ) , ) }   ))); temporary!(__tmp_47 = Rc::new(RefCell::new(  { let __object = field_ptr!(transform_229.with(|v| v.as_pointer()) , __base) ; temporary!(__tmp_48 = Rc::new(RefCell::new(lambda! ( { let s : Ptr< Vec<i8> > = s .as_pointer() ;
let k : Ptr< i32 > = k .as_pointer() ;
} , | __return: Ptr< Vec<i8> > , mut i : i32 , | { __return .write ( { temporary!(__tmp_49: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s =  { ( *s.upgrade().deref()  ).clone() } ; __s.append_chars(( *temporary!(__tmp_49 = Rc::new(RefCell::new(i32::format_into(   i * (k.read())    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()  ).chars()); __s} } ) ;
return ;
;
} ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_views_of_captures_cpp_20_65_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_48.as_pointer() ) , ) }   ))); operator_bitor_209 ( RvalueRef ::bind ( __tmp_44.as_pointer() ) , RvalueRef ::bind ( __tmp_47.as_pointer() ) , ) }   ))); temporary!(__tmp_50,   { temporary!(__tmp_51 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"--" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(join_with_259.with(|v| v.as_pointer()) , __base) ) , __tmp_50.as_pointer() , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) }   ); operator_bitor_210 ( __tmp_42.as_pointer() , RvalueRef ::bind ( __tmp_43.as_pointer() ) , RvalueRef ::bind ( __tmp_50.as_pointer() ) , ) }   ) ;
        let __begin1 : Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_6 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Sentinel_false_ > = Rc::new(RefCell::new(  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_248(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut ch : i8 =  (  { std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer().read()  ;
                printf!(b"%c", ch as i32);
            }
            std_ranges_join_with_view_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____std_ranges_owning_view_std_basic_string_char_____Iterator_false_ :: operator_inc_12 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(v, CxxVector<CxxVector<i32>>, |v| {
        temporary!(__tmp_52: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            v.clone(),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_52, {
                    CxxVector::construct(
                        __tmp_52.as_pointer().decay().offset(0),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay(),
                            2,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    CxxVector::construct(
                        __tmp_52.as_pointer().decay().offset(1),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            (Rc::new(RefCell::new(Box::<[_]>::from([3])))).decay(),
                            1,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                    CxxVector::construct(__tmp_52.as_pointer().decay().offset(2), ());
                })
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<std_ranges_views___adaptor__Partial_std_ranges_views__JoinWith__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__ > = temporary!(__tmp_53 = Rc::new(RefCell::new(  { temporary!(__tmp_54 = Rc::new(RefCell::new(  { temporary!(__tmp_55 = Rc::new(RefCell::new(0 ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__JoinWith_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(join_with_259.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_55.as_pointer() ) , ) }   ))); operator_bitor_211 ( LvalueRef ::bind ( v .as_pointer() ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , ) }   ))) ;
        let __begin1 : Value<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__::begin_6 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int_______std_ranges_single_view_int__::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_253(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x : i32 =  (  { std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer().read()  ;
                printf!(b"%d ", x);
            }
            std_ranges_join_with_view_std_ranges_ref_view_std_vector_std_vector_int_____std_ranges_single_view_int____Iterator_false_ :: operator_inc_12 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    {
        temporary!(__tmp_57: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = temporary!(__tmp_56,   { temporary!(__tmp_57 = Rc::new(RefCell::new((Rc::new(RefCell::new( { ( *s.borrow()  ).clone() } )), Rc::new(RefCell::new( 3  ))) ))); std_ranges_views__Single :: operator_call_1_struct_std_pair_class_std_basic_string_char___int_ ( LvalueRef::bind(single_201.with(|v| v.as_pointer()) ) , __tmp_56.as_pointer() , RvalueRef ::bind ( __tmp_57.as_pointer() ) , ) }   ) ;
        let __begin1: Value<Ptr<(Value<Vec<i8>>, Value<i32>)>> = Rc::new(RefCell::new({
            std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::begin_5 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        let __end1: Value<Ptr<(Value<Vec<i8>>, Value<i32>)>> = Rc::new(RefCell::new({
            std_ranges_single_view_std_pair_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::end_7 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<(Value<Vec<i8>>, Value<i32>)> = (*__begin1.borrow()).clone();
            printf!(
                b"%s%d\n",
                { (*p.upgrade().deref()).0.decay() },
                *(*p.upgrade().deref()).1.borrow()
            );
        }
    }
    let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut i: i32| -> i32 {
            {
                return i + 1;
            }
        },
    )));
    let t : Value<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__ > = Rc::new(RefCell::new({ temporary!(__tmp_59: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_58: Value<std_ranges_single_view_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_60: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_views_of_captures_cpp_31_12__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_58 = Rc::new(RefCell::new(  { temporary!(__tmp_59 = Rc::new(RefCell::new(7 ))); std_ranges_views__Single :: operator_call_1_int ( LvalueRef::bind(single_201.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_59.as_pointer() ) , ) }   ))); temporary!(__tmp_60 = Rc::new(RefCell::new(  { std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_views_of_captures_cpp_31_12__ref ( LvalueRef::bind(field_ptr!(transform_229.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( f .as_pointer() ) , ) }   ))); operator_bitor_212 ( RvalueRef ::bind ( __tmp_58.as_pointer() ) , RvalueRef ::bind ( __tmp_60.as_pointer() ) , ) }   } )) ;
    {
        temporary!(__tmp_61: Value<std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12____Iterator_false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(  { std_ranges_transform_view_std_ranges_single_view_int____lambda_at_views_of_captures_cpp_31_12__::begin_5 ( LvalueRef::bind(t .as_pointer() ) , ) }   )))) , )
        })
    };
    0
}
pub fn raw_address_260(object: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_261(object: LvalueRef<RandomAccessIterator<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_262(object: LvalueRef<Ptr<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_263(object: LvalueRef<RandomAccessIterator<i32>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_264(object: LvalueRef<Ptr<i32>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_265(
    object: LvalueRef<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_266(
    object: LvalueRef<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_267(
    object: LvalueRef<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_268(object: LvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_19(
    mut location: Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
) -> Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_260(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>();
            (__p.clone()).write((*args.upgrade().deref()).move_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_21(
    mut location: Ptr<RandomAccessIterator<i8>>,
    args: RvalueRef<RandomAccessIterator<i8>>,
) -> Ptr<RandomAccessIterator<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_261(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<RandomAccessIterator<i8>>();
            Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_23(mut location: Ptr<Ptr<i8>>, args: RvalueRef<Ptr<i8>>) -> Ptr<Ptr<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_262(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Ptr<i8>>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_25(
    mut location: Ptr<RandomAccessIterator<i32>>,
    args: RvalueRef<RandomAccessIterator<i32>>,
) -> Ptr<RandomAccessIterator<i32>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_263(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<RandomAccessIterator<i32>>();
            Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_27(mut location: Ptr<Ptr<i32>>) -> Ptr<Ptr<i32>> {
    {
        return {
            let __p = ({ raw_address_264(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Ptr<i32>>();
            (__p.clone()).write(Ptr::<i32>::null());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_29(mut location: Ptr<Ptr<i32>>, args: RvalueRef<Ptr<i32>>) -> Ptr<Ptr<i32>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_264(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Ptr<i32>>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_269 ( mut location : Ptr< std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<RandomAccessIterator<i8> >, ) -> Ptr< std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_265 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >();
            std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_3(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_270 ( mut location : Ptr< std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<Ptr< i8 > >, ) -> Ptr< std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_265 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >();
            std___cpp2rust_union_true__char_ptr____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_2(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_271 ( mut location : Ptr< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<RandomAccessIterator<i8> >, ) -> Ptr< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_266 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >();
            std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_3(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_272 ( mut location : Ptr< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<RandomAccessIterator<i8> >, ) -> Ptr< std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_266 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >();
            std___cpp2rust_union_true____gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::construct_2(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_273 ( mut location : Ptr< std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > , args_1: LvalueRef<Const<std_in_place_index_t_1_ >>, args_2: RvalueRef<RandomAccessIterator<i32> >, ) -> Ptr< std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_267 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >();
            std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_3(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_274 ( mut location : Ptr< std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > , args: LvalueRef<Const<std_in_place_index_t_0_ >>, ) -> Ptr< std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
    let args = args.const_cast();
    {
        return {
            let __p = (  { raw_address_267 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >();
            std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_1(__p.clone(), {  *args.upgrade().deref()   }) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn construct_at_275 ( mut location : Ptr< std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > , args_1: LvalueRef<Const<std_in_place_index_t_0_ >>, args_2: RvalueRef<Ptr< i32 > >, ) -> Ptr< std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = (  { raw_address_267 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >();
            std___cpp2rust_union_true__int_ptr____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::construct_2(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_31(
    mut location: Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
) -> Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_260(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>();
            (__p.clone()).write({ (*args.upgrade().deref()).copy_from() });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_198(
    mut location: Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: RvalueRef<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
) -> Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_268(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>();
            (__p.clone()).write((*args.upgrade().deref()).move_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_197(
    mut location: Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>>,
    args: LvalueRef<Const<FnPtr<fn(Ptr<Vec<i8>>, i32)>>>,
) -> Ptr<FnPtr<fn(Ptr<Vec<i8>>, i32)>> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_268(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(Ptr<Vec<i8>>, i32)>>();
            (__p.clone()).write((*args.upgrade().deref()).copy_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl CopyAssignable for std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache___gnu_cxx___normal_iterator_std_vector_int__std_allocator_int___ptr__std_vector_std_vector_int__std_allocator_int____std_allocator_std_vector_int__std_allocator_int______::move_assign is never defined") } }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_15_65____Iterator_false__::move_assign is never defined") } }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_iota_view_int__int____lambda_at_views_of_captures_cpp_20_65____Iterator_false__::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = begin_9.with(|_| ());
    let _ = end_10.with(|_| ());
    let _ = size_11.with(|_| ());
    let _ = empty_12.with(|_| ());
    let _ = data_13.with(|_| ());
    let _ = cbegin_14.with(|_| ());
    let _ = cend_15.with(|_| ());
    let _ = advance_16.with(|_| ());
    let _ = prev_17.with(|_| ());
    let _ = trivial__34.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_35.with(|_| ());
    let _ = variant_npos_41.with(|_| ());
    let _ = __trivial_42.with(|_| ());
    let _ = __copies_45.with(|_| ());
    let _ = __moves_48.with(|_| ());
    let _ = __copy_assigns_51.with(|_| ());
    let _ = __move_assigns_54.with(|_| ());
    let _ = __trivial_59.with(|_| ());
    let _ = __copies_60.with(|_| ());
    let _ = __moves_61.with(|_| ());
    let _ = __copy_assigns_62.with(|_| ());
    let _ = __move_assigns_63.with(|_| ());
    let _ = __trivial_66.with(|_| ());
    let _ = __copies_69.with(|_| ());
    let _ = __moves_72.with(|_| ());
    let _ = __copy_assigns_75.with(|_| ());
    let _ = __move_assigns_78.with(|_| ());
    let _ = __trivial_83.with(|_| ());
    let _ = __copies_85.with(|_| ());
    let _ = __moves_87.with(|_| ());
    let _ = __copy_assigns_89.with(|_| ());
    let _ = __move_assigns_91.with(|_| ());
    let _ = __trivial_93.with(|_| ());
    let _ = __copies_95.with(|_| ());
    let _ = __moves_97.with(|_| ());
    let _ = __copy_assigns_99.with(|_| ());
    let _ = __move_assigns_101.with(|_| ());
    let _ = __trivial_103.with(|_| ());
    let _ = __copies_105.with(|_| ());
    let _ = __moves_107.with(|_| ());
    let _ = __copy_assigns_109.with(|_| ());
    let _ = __move_assigns_111.with(|_| ());
    let _ = variant_size_v_113.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_115.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_117.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_118.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_119.with(|_| ());
    let _ = __cpp2rust_is_made_first_120.with(|_| ());
    let _ = __cpp2rust_is_made_first_124.with(|_| ());
    let _ = __cpp2rust_is_made_first_128.with(|_| ());
    let _ = __cpp2rust_is_made_first_129.with(|_| ());
    let _ = __cpp2rust_is_made_first_133.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_44.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_43.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_68.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_67.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_84.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_94.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_104.with(|_| ());
    let _ = single_201.with(|_| ());
    let _ = iota_202.with(|_| ());
    let _ = _S_has_simple_call_op_213.with(|_| ());
    let _ = all_214.with(|_| ());
    let _ = _S_arity_227.with(|_| ());
    let _ = _S_has_simple_extra_args_228.with(|_| ());
    let _ = transform_229.with(|_| ());
    let _ = _S_arity_231.with(|_| ());
    let _ = _S_has_simple_extra_args_232.with(|_| ());
    let _ = _S_has_simple_extra_args_234.with(|_| ());
    let _ = _S_has_simple_extra_args_236.with(|_| ());
    let _ = _S_ref_is_glvalue_238.with(|_| ());
    let _ = _S_ref_is_glvalue_240.with(|_| ());
    let _ = _S_ref_is_glvalue_241.with(|_| ());
    let _ = _S_ref_is_glvalue_242.with(|_| ());
    let _ = _S_ref_is_glvalue_244.with(|_| ());
    let _ = _S_ref_is_glvalue_245.with(|_| ());
    let _ = _S_ref_is_glvalue_246.with(|_| ());
    let _ = _S_ref_is_glvalue_247.with(|_| ());
    let _ = _S_ref_is_glvalue_249.with(|_| ());
    let _ = _S_ref_is_glvalue_251.with(|_| ());
    let _ = _S_ref_is_glvalue_252.with(|_| ());
    let _ = _S_ref_is_glvalue_254.with(|_| ());
    let _ = _S_arity_255.with(|_| ());
    let _ = _S_has_simple_extra_args_256.with(|_| ());
    let _ = _S_has_simple_extra_args_257.with(|_| ());
    let _ = _S_has_simple_extra_args_258.with(|_| ());
    let _ = join_with_259.with(|_| ());
}
