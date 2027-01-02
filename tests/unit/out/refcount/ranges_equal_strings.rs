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
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i8>,
    ) -> LvalueRef<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_const_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i8>>,
    ) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        return LvalueRef::bind((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_equal_to {}
impl std_ranges_equal_to {
    pub fn operator_call_1_const_char_ref_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i8>>,
        u_: LvalueRef<i8>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        let u_ = u_.as_pointer();
        return { (t_.read()) as i32 } == { (u_.read()) as i32 };
    }
    pub fn operator_call_1_const_char_ref_const_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i8>>,
        u_: LvalueRef<Const<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        let u_ = u_.const_cast();
        return { (t_.read()) as i32 } == { (u_.read()) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unreachable_sentinel_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn __memcmp_1(mut first1_: Ptr<i8>, mut first2_: Ptr<i8>, mut num_: usize) -> i32 {
    const _: () = assert!(
        ::std::mem::size_of::<i8>() == ::std::mem::size_of::<i8>(),
        "sizeof(_Tp) == sizeof(_Up)"
    );;
    {
        return ((first1_).to_any()).memcmp(
            &((first2_).to_any()),
            (::std::mem::size_of::<i8>() as u64).wrapping_mul(num_ as u64) as usize,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __memcmp_2(mut first1_: Ptr<i32>, mut first2_: Ptr<i32>, mut num_: usize) -> i32 {
    const _: () = assert!(
        ::std::mem::size_of::<i32>() == ::std::mem::size_of::<i32>(),
        "sizeof(_Tp) == sizeof(_Up)"
    );;
    {
        return ((first1_).to_any()).memcmp(
            &((first2_).to_any()),
            (::std::mem::size_of::<i32>() as u64).wrapping_mul(num_ as u64) as usize,
        );
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static disable_sized_range_3: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_4: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_int__ref_arr3arr() -> bool {
        {
            return true;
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
    fn _S_noexcept_1_class_std_ranges_subrange_const_char_ptr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        t_: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return t_.offset((0) as isize);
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
    }
    pub fn operator_call_2_class_std_ranges_subrange_const_char_ptr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long_long__unsigned_long_long_>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long_long__unsigned_long_long_::begin(
                        LvalueRef::bind((t_).clone()),
                    )
                };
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
    fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_int__ref_arr3arr() -> bool {
        {
            return true;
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
    fn _S_noexcept_1_class_std_ranges_subrange_const_char_ptr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        t_: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return t_.offset((3 as usize) as isize);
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
    }
    pub fn operator_call_2_class_std_ranges_subrange_const_char_ptr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long_long__unsigned_long_long_>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long_long__unsigned_long_long_::end_9(
                        LvalueRef::bind((t_).clone()),
                    )
                };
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
    fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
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
impl std_ranges___access__Empty {
    fn _S_noexcept_1_class_std_basic_string_view_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return {
                std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                    (t_).clone(),
                ))
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_5: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_6: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_7: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_8: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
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
pub struct std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__
{}
thread_local!(
    pub static enable_view_9: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_view_10: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_11: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
impl std_ranges___distance_fn {
    pub fn operator_call_2_const_char_ptr_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<Ptr<i8>>>,
        last_: LvalueRef<Const<Ptr<i8>>>,
    ) -> isize {
        let this = this.const_cast();
        let first_ = first_.const_cast();
        let last_ = last_.const_cast();
        return ((last_.read()) - (first_.read())) as i64 as isize;
    }
    pub fn operator_call_2_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<Ptr<i32>>>,
        last_: LvalueRef<Const<Ptr<i32>>>,
    ) -> isize {
        let this = this.const_cast();
        let first_ = first_.const_cast();
        let last_ = last_.const_cast();
        return ((last_.read()) - (first_.read())) as i64 as isize;
    }
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<RandomAccessIterator<i8>>>,
        last_: LvalueRef<Const<RandomAccessIterator<i8>>>,
    ) -> i64 {
        let this = this.const_cast();
        let first_ = first_.const_cast();
        let last_ = last_.const_cast();
        return ({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((last_).clone()).bind_lvalue_const(),
                ((first_).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }) as i64;
    }
    pub fn operator_call_3_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> isize {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return ({
                std_ranges___access__Size::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(size_7.with(|v| v.as_pointer())),
                    LvalueRef::bind((r_).clone()),
                )
            }) as isize;
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static distance_12: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_13: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __invoke_14(f: LvalueRef<std_identity>, args: LvalueRef<Const<i8>>) -> LvalueRef<Const<i8>> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_const_char_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(f: LvalueRef<std_identity>, args: LvalueRef<i8>) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_char_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_16(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<Const<i8>>,
    args_2: LvalueRef<i8>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_equal_to::operator_call_1_const_char_ref_char_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_17(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<Const<i8>>,
    args_2: LvalueRef<Const<i8>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            std_ranges_equal_to::operator_call_1_const_char_ref_const_char_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __is_normal_iterator_18: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_normal_iterator_19: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_normal_iterator_20: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___equal_fn {}
impl std_ranges___equal_fn {
    pub fn operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        first1_: Ptr<i8>,
        last1_: Ptr<i8>,
        first2_: Ptr<i8>,
        last2_: Ptr<i8>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let first1_: Value<Ptr<i8>> = Rc::new(RefCell::new(first1_));
        let last1_: Value<Ptr<i8>> = Rc::new(RefCell::new(last1_));
        let first2_: Value<Ptr<i8>> = Rc::new(RefCell::new(first2_));
        let last2_: Value<Ptr<i8>> = Rc::new(RefCell::new(last2_));
        {
            {
                {
                    let mut d1_: isize = {
                        std_ranges___distance_fn::operator_call_2_const_char_ptr_const_char_ptr(
                            LvalueRef::bind(distance_12.with(|v| v.as_pointer())),
                            LvalueRef::bind(first1_.as_pointer()),
                            LvalueRef::bind(last1_.as_pointer()),
                        )
                    };
                    let mut d2_: isize = {
                        std_ranges___distance_fn::operator_call_2_const_char_ptr_const_char_ptr(
                            LvalueRef::bind(distance_12.with(|v| v.as_pointer())),
                            LvalueRef::bind(first2_.as_pointer()),
                            LvalueRef::bind(last2_.as_pointer()),
                        )
                    };
                    if d1_ != d2_ {
                        return false;
                    };
                    let mut use_memcmp_: bool =
                        ((true) || (false)) && ((1_u32) != 0) && (true) && (true) && (true);
                    {
                        {
                            let mut len_: usize = (((*last1_.borrow()).clone()
                                - (*first1_.borrow()).clone())
                                as i64) as usize;
                            if len_ != 0 {
                                return !(({
                                    __memcmp_1(
                                        { (*first1_.borrow()).clone() },
                                        { (*first2_.borrow()).clone() },
                                        len_,
                                    )
                                }) != 0);
                            }
                        }
                        return true;
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_int_ptr_int_ptr_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        first1_: Ptr<i32>,
        last1_: Ptr<i32>,
        first2_: Ptr<i32>,
        last2_: Ptr<i32>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let first1_: Value<Ptr<i32>> = Rc::new(RefCell::new(first1_));
        let last1_: Value<Ptr<i32>> = Rc::new(RefCell::new(last1_));
        let first2_: Value<Ptr<i32>> = Rc::new(RefCell::new(first2_));
        let last2_: Value<Ptr<i32>> = Rc::new(RefCell::new(last2_));
        {
            {
                {
                    let mut d1_: isize = {
                        std_ranges___distance_fn::operator_call_2_int_ptr_int_ptr(
                            LvalueRef::bind(distance_12.with(|v| v.as_pointer())),
                            LvalueRef::bind(first1_.as_pointer()),
                            LvalueRef::bind(last1_.as_pointer()),
                        )
                    };
                    let mut d2_: isize = {
                        std_ranges___distance_fn::operator_call_2_int_ptr_int_ptr(
                            LvalueRef::bind(distance_12.with(|v| v.as_pointer())),
                            LvalueRef::bind(first2_.as_pointer()),
                            LvalueRef::bind(last2_.as_pointer()),
                        )
                    };
                    if d1_ != d2_ {
                        return false;
                    };
                    let mut use_memcmp_: bool =
                        ((true) || (false)) && ((1_u32) != 0) && (true) && (true) && (true);
                    {
                        {
                            let mut len_: usize = (((*last1_.borrow()).clone()
                                - (*first1_.borrow()).clone())
                                as i64) as usize;
                            if len_ != 0 {
                                return !(({
                                    __memcmp_2(
                                        { (*first1_.borrow()).clone() },
                                        { (*first2_.borrow()).clone() },
                                        len_,
                                    )
                                }) != 0);
                            }
                        }
                        return true;
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_const_char_ptr_const_char_ptr_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        first1_: Ptr<i8>,
        last1_: Ptr<i8>,
        first2_: ParameterObject<RandomAccessIterator<i8>>,
        last2_: ParameterObject<RandomAccessIterator<i8>>,
        pred_: std_ranges_equal_to,
        proj1_: std_identity,
        proj2_: std_identity,
    ) -> bool {
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let first1_: Value<Ptr<i8>> = Rc::new(RefCell::new(first1_));
        let last1_: Value<Ptr<i8>> = Rc::new(RefCell::new(last1_));
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        {
            {
                {
                    let mut d1_: isize = {
                        std_ranges___distance_fn::operator_call_2_const_char_ptr_const_char_ptr(
                            LvalueRef::bind(distance_12.with(|v| v.as_pointer())),
                            LvalueRef::bind(first1_.as_pointer()),
                            LvalueRef::bind(last1_.as_pointer()),
                        )
                    };
                    let mut d2_: i64 = {
                        std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(distance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first2_ ).clone() ) , LvalueRef ::bind ( (last2_ ).clone() ) , )
                    };
                    if d1_ != (d2_ as isize) {
                        return false;
                    };
                    let mut use_memcmp_: bool =
                        ((true) || (false)) && ((0_u32) != 0) && (true) && (true) && (true);
                    {
                        'loop_: while { (*first1_.borrow()).clone() } != {
                            (*last1_.borrow()).clone()
                        } {
                            'for_body: {
                                if !(({
                                    __invoke_16(
                                        LvalueRef::bind(pred_.as_pointer()),
                                        LvalueRef::bind(
                                            ({
                                                __invoke_14(
                                                    LvalueRef::bind(proj1_.as_pointer()),
                                                    LvalueRef::bind({
                                                        (*first1_.borrow()).clone()
                                                    }),
                                                )
                                            })
                                            .const_cast(),
                                        ),
                                        LvalueRef::bind(
                                            ({
                                                __invoke_15(
                                                    LvalueRef::bind(proj2_.as_pointer()),
                                                    LvalueRef::bind(
                                                        (Indirection::indirection(
                                                            ((first2_).clone()).bind_lvalue_const(),
                                                        ))
                                                        .as_pointer(),
                                                    ),
                                                )
                                            })
                                            .as_pointer(),
                                        ),
                                    )
                                }) as bool)
                                {
                                    return false;
                                }
                            }
                            {
                                (*first1_.borrow_mut()).prefix_inc();
                                &(PrefixIncrement::prefix_increment(
                                    ((first2_).clone()).bind_lvalue(),
                                )
                                .as_pointer())
                            };
                        }
                        return true;
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_view_char__class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        r2_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        return {
            std_ranges___equal_fn :: operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((  this   ).clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   , pred_ , proj1_ , proj2_ , )
        };
    }
    pub fn operator_call_2_int__ref_arr3arr_int__ref_arr3arr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: Ptr<i32>,
        r2_: Ptr<i32>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        return {
            std_ranges___equal_fn :: operator_call_1_int_ptr_int_ptr_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((  this   ).clone()) ,   { std_ranges___access__Begin :: operator_call_2_int__ref_arr3arr ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , (r1_ ).clone() , ) }   ,   { std_ranges___access__End :: operator_call_2_int__ref_arr3arr ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , (r1_ ).clone() , ) }   ,   { std_ranges___access__Begin :: operator_call_2_int__ref_arr3arr ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , (r2_ ).clone() , ) }   ,   { std_ranges___access__End :: operator_call_2_int__ref_arr3arr ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , (r2_ ).clone() , ) }   , pred_ , proj1_ , proj2_ , )
        };
    }
    pub fn operator_call_2_class_std_basic_string_view_char__class_std_basic_string_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        r2_: RvalueRef<Vec<i8>>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_0: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __object = (this).clone();
                temporary!(
                    __tmp_0,
                    std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_0.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_1,
                    std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_1.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___equal_fn :: operator_call_1_const_char_ptr_const_char_ptr_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   , ParameterObject::bind(__tmp_0.as_pointer()) , ParameterObject::bind(__tmp_1.as_pointer()) , pred_ , proj1_ , proj2_ , )
            };
        };
    }
    pub fn operator_call_2_class_std_ranges_subrange_const_char_ptr__ref_class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: LvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
        r2_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        return {
            std_ranges___equal_fn :: operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((  this   ).clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   , pred_ , proj1_ , proj2_ , )
        };
    }
}
thread_local!(
    pub static equal_21: Value<std_ranges___equal_fn> =
        Rc::new(RefCell::new(<std_ranges___equal_fn>::default()));
);
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut i_: Ptr<i8>, mut s_: Ptr<i8>) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() );
        field!(this, _M_begin).write((i_).clone());
        field!(this, _M_end).write((s_).clone());
        std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_::constructor_1(
            field_ptr!(this, _M_size),
            0_u64,
        );
    }
}
thread_local!(
    static _S_store_size_22: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_ {}
impl std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_ {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: u64) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(8)] _M_begin : Ptr< i8 > , #[offset(8)] #[byte_size(8)] _M_end : Ptr< i8 > , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_ , }
impl std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() );
        field!(this, _M_begin).write(Ptr::<i8>::null());
        field!(this, _M_end).write(Ptr::<i8>::null());
        std_ranges_subrange_const_char_ptr___Size_unsigned_long__false_::constructor_1(
            field_ptr!(this, _M_size),
            0_u64,
        );
    }
    pub fn begin_8(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_begin).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, _M_end).cloned();
    }
}
pub fn get_23(
    r_: RvalueRef<
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
    >,
) -> Ptr<i8> {
    let r_ = r_.as_pointer();
    {
        return {
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((r_ ).clone()) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn get_24(
    r_: RvalueRef<
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
    >,
) -> Ptr<i8> {
    let r_ = r_.as_pointer();
    {
        return {
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::end(
                LvalueRef::bind((r_).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___search_fn {}
impl std_ranges___search_fn {
    pub fn operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        mut first1_: Ptr<i8>,
        mut last1_: Ptr<i8>,
        mut first2_: Ptr<i8>,
        mut last2_: Ptr<i8>,
        pred_: std_ranges_equal_to,
        proj1_: std_identity,
        proj2_: std_identity,
    ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
        let this = this.const_cast();
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        if ({ (first1_).clone() } == { (last1_).clone() })
            || ({ (first2_).clone() } == { (last2_).clone() })
        {
            return {
                let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), (first1_ ).clone() , (first1_ ).clone() ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        'loop_: while true {
            'loop_: while true {
                if { (first1_).clone() } == { (last1_).clone() } {
                    return {
                        let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), (first1_ ).clone() , (first1_ ).clone() ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    __invoke_17(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_14(
                                    LvalueRef::bind(proj1_.as_pointer()),
                                    LvalueRef::bind((first1_).clone()),
                                )
                            })
                            .const_cast(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_14(
                                    LvalueRef::bind(proj2_.as_pointer()),
                                    LvalueRef::bind((first2_).clone()),
                                )
                            })
                            .const_cast(),
                        ),
                    )
                } {
                    break;
                }
                first1_.prefix_inc();
            }
            let mut cur1_: Ptr<i8> = (first1_).clone();
            let mut cur2_: Ptr<i8> = (first2_).clone();
            'loop_: while true {
                if { (*cur2_.prefix_inc()).clone() } == { (last2_).clone() } {
                    return {
                        let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), (first1_ ).clone() , ( *cur1_ .prefix_inc()  ).clone() ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if { (*cur1_.prefix_inc()).clone() } == { (last1_).clone() } {
                    return {
                        let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), (cur1_ ).clone() , (cur1_ ).clone() ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if !(({
                    __invoke_17(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_14(
                                    LvalueRef::bind(proj1_.as_pointer()),
                                    LvalueRef::bind((cur1_).clone()),
                                )
                            })
                            .const_cast(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_14(
                                    LvalueRef::bind(proj2_.as_pointer()),
                                    LvalueRef::bind((cur2_).clone()),
                                )
                            })
                            .const_cast(),
                        ),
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
    pub fn operator_call_2_class_std_ranges_subrange_const_char_ptr__class_std_basic_string_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        r1_: RvalueRef<
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
        >,
        r2_: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut pred_: std_ranges_equal_to,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        return {
            std_ranges___search_fn :: operator_call_1_const_char_ptr_const_char_ptr_const_char_ptr_const_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((  this   ).clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   , pred_ , proj1_ , proj2_ , )
        };
    }
}
thread_local!(
    pub static search_25: Value<std_ranges___search_fn> =
        Rc::new(RefCell::new(<std_ranges___search_fn>::default()));
);
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_5_1(this: Ptr<Self>, mut first: Ptr<i8>, mut last: Ptr<i8>) {
        field!(this, data_).write(if { (first).clone() } == { (last).clone() } {
            Ptr::<i8>::null()
        } else {
            (first).clone()
        });
        field!(this, size_).write((((last).clone() - (first).clone()) as i64) as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
pub fn operator_literal_sv_27(
    mut chars: Ptr<i8>,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            (chars).clone(),
            n,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__
{
    #[offset(0)]
    #[byte_size(8)]
    pub value:
        Ptr<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_>,
}
impl std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { value : Ptr::<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_construct_1_class_std_ranges_subrange_const_char_ptr_ ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); field!(field!(this , _M_payload), value) .write( { Ptr::alloc( ( *args.upgrade().deref()  ).clone() )  } ) ;
field!(this , _M_engaged) .write( true ) ;
} }
impl Default for std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , }
impl std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return field!(field!(this , _M_payload), _M_engaged).read() ;
} pub fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > { let this = this.const_cast(); return LvalueRef ::bind ( field!(field!(field!(this , _M_payload), _M_payload), value).cloned() ) ;
} pub fn _M_reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
field!(field!(field!(this , _M_payload), _M_payload), value) .write( Ptr::<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_>::null() ) ;
field!(field!(this , _M_payload), _M_engaged) .write( false ) ;
} }
impl Destructible for std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , } } } }
thread_local!(
    pub static __is_span_28: Value<bool> = Rc::new(RefCell::new(false));
);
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
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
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
    pub fn begin_5(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return { std_ranges_single_view_char_::data_10(LvalueRef::bind(this.clone())) };
    }
    pub fn end_7(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return ({ std_ranges_single_view_char_::data_10(LvalueRef::bind(this.clone())) })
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_long_long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_unsigned_long_long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_long_long__long_long___Sentinel {
    #[offset(0)]
    _M_bound: i64,
}
impl std_ranges_iota_view_long_long__long_long___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_long_long__long_long___Sentinel {
    fn default() -> Self {
        { std_ranges_iota_view_long_long__long_long___Sentinel { _M_bound: 0_i64 } }
    }
}
pub fn operator_cmp_29(
    x_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_value).read()),
        &(field!(y_, _M_value).read()),
    ));
}
pub fn operator_sub_30(
    x_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_long_long__long_long___Iterator>>,
) -> i128 {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    {
        {
            return { field!(x_, _M_value).read() as i128 } - {
                field!(y_, _M_value).read() as i128
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_long_long__long_long___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_long_long_,
    #[offset(0)]
    _M_value: i64,
}
impl std_ranges_iota_view_long_long__long_long___Iterator {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value_: i64) {
        field!(this, __base)
            .write(<std_ranges___detail___iota_view_iter_cat_long_long_>::default());
        field!(this, _M_value).write(value_);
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
        {
            std_ranges_iota_view_long_long__long_long___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_long_long_>::default(),
                _M_value: 0_i64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_iota_view_long_long__long_long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__,
    #[offset(0)]
    _M_value: i64,
    #[offset(8)]
    _M_bound: i64,
}
impl std_ranges_iota_view_long_long__long_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: i64, mut bound_: i64) {
        field!(this, __base).write(
            <std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__>::default(),
        );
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
    pub fn begin(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_long_long__long_long___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_long_long__long_long___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_long_long__long_long___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_value).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_long_long__long_long___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_long_long__long_long___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_long_long__long_long___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Default for std_ranges_iota_view_long_long__long_long_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_long_long__long_long_ {
                __base:
                    <std_ranges_view_interface_std_ranges_iota_view_long_long__long_long__>::default(
                    ),
                _M_value: 0_i64,
                _M_bound: 0_i64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
    #[offset(0)]
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
    fn default() -> Self {
        {
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Sentinel {
                _M_bound: 0_u64,
            }
        }
    }
}
pub fn operator_cmp_31(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_value).read()),
        &(field!(y_, _M_value).read()),
    ));
}
pub fn operator_sub_32(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator>>,
) -> i128 {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    {
        {
            return if { field!(y_, _M_value).read() } > { field!(x_, _M_value).read() } {
                -(((field!(y_, _M_value).read()).wrapping_sub(field!(x_, _M_value).read())) as i128)
            } else {
                ((field!(x_, _M_value).read()).wrapping_sub(field!(y_, _M_value).read())) as i128
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_unsigned_long_long_,
    #[offset(0)]
    _M_value: u64,
}
impl std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value_: u64) {
        field!(this, __base)
            .write(<std_ranges___detail___iota_view_iter_cat_unsigned_long_long_>::default());
        field!(this, _M_value).write(value_);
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
        {
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_unsigned_long_long_>::default(),
                _M_value: 0_u64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__,
    #[offset(0)]
    _M_value: u64,
    #[offset(8)]
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: u64, mut bound_: u64) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ >::default() );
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
    pub fn begin(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_value).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Default for std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_unsigned_long_long__unsigned_long_long_ { __base : <std_ranges_view_interface_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ >::default() , _M_value : 0_u64 , _M_bound : 0_u64 , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Iota {}
impl std_ranges_views__Iota {
    pub fn operator_call_2_long_long_long_long(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i64>,
        f_: RvalueRef<i64>,
    ) -> std_ranges_iota_view_long_long__long_long_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        let f_ = f_.as_pointer();
        return {
            let __v: Value<std_ranges_iota_view_long_long__long_long_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_long_long__long_long_::constructor_3(
                __v.as_pointer(),
                e_.read(),
                f_.read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static iota_33: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn operator_call_2_class_std_basic_string_view_char_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_2: Value<std_ranges_views__Take > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__Take::operator_call_1_class_std_basic_string_view_char__long(
                    LvalueRef::bind(temporary!(
                        __tmp_2 = Rc::new(RefCell::new(<std_ranges_views__Take>::default()))
                    )),
                    RvalueRef::bind((r_).clone()),
                    field!(this, _M_arg).read() as i64,
                )
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{}
pub fn operator_bitor_35(
    r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_basic_string_view_char_ ( LvalueRef::bind((self__ ).clone()) , RvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() );   { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
} pub fn operator_assign_6 ( this: LvalueRef<Self> , val_ : std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ , ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let val_ : Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(val_)) ;
  { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std___cpp2rust_optional_payload_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_construct_1_class_std_ranges_subrange_const_char_ptr_ ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , _M_payload) ) , RvalueRef ::bind ( val_ .as_pointer() ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_is_engaged ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} pub fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > { let this = this.as_pointer(); return LvalueRef ::bind ( (  { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if   ((other_ ).clone()) != this   {   { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let other_ = other_.as_pointer();   { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ { __base : <std__Optional_base_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , } } } }
thread_local!(
    pub static __is_empty_view_36: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_basic_string_view_37: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __is_iota_view_38: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_arity_39: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_40: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Take {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
}
impl std_ranges_views__Take {
    pub fn operator_call_1_class_std_basic_string_view_char__long(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        mut n_: i64,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                n_ = libcc2rs::min(
                    ({
                        std_ranges___distance_fn :: operator_call_3_class_std_basic_string_view_char__ref ( LvalueRef::bind(distance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                    }) as i64,
                    n_,
                );
                let mut begin_: Ptr<i8> = {
                    std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                };
                let mut end_: Ptr<i8> = begin_.offset((n_) as isize);
                {
                    {
                        return {
                            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                                __v.as_pointer(),
                                (begin_).clone(),
                                (end_).clone(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static take_41: Value<std_ranges_views__Take> =
        Rc::new(RefCell::new(<std_ranges_views__Take>::default()));
);
pub fn operator_eq_42(
    x_: LvalueRef<Const<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator >>,
    y_: LvalueRef<Const<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({ field!(x_, _M_cur).cloned() } == { field!(y_, _M_cur).cloned() })
        && ({ field!(x_, _M_trailing_empty).read() as i32 } == {
            field!(y_, _M_trailing_empty).read() as i32
        });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ > , #[offset(8)] #[byte_size(8)] _M_cur : Ptr< i8 > , #[offset(16)] #[byte_size(16)] _M_next : std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ , #[offset(32)] _M_trailing_empty : bool , }
impl std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_parent).write(Ptr::<std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___>::null() );
        field!(this, _M_cur).write(Ptr::<i8>::null());
        std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_1(field_ptr!(this, _M_next)) ;
        field!(this, _M_trailing_empty).write(false);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut parent_: Ptr< std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ >,
        mut current_: Ptr<i8>,
        mut next_: std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
    ) {
        field!(this, _M_parent).write((parent_).clone());
        field!(this, _M_cur).write((current_).clone());
        field!(this, _M_next).write((next_).clone());
        field!(this, _M_trailing_empty).write(false);
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ {
        let this = this.const_cast();
        return {
            let __v: Value<
                std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), field!(this , _M_cur).cloned() ,   { std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(field_ptr!(this , _M_next) ) , ) }   ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator,
    > {
        let this = this.as_pointer();
        let __rhs = {
            std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(field_ptr!(this , _M_next) ) , )
        };
        field!(this, _M_cur).write(__rhs);
        if { field!(this, _M_cur).cloned() } != {
            {
                std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                    LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                    LvalueRef::bind(field_ptr!(field!(this, _M_parent).cloned(), _M_base)),
                )
            }
        } {
            let __rhs = {
                std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(field_ptr!(this , _M_next) ) , )
            };
            field!(this, _M_cur).write(__rhs);
            if { field!(this, _M_cur).cloned() } == {
                {
                    std_ranges___access__End::operator_call_2_class_std_basic_string_view_char__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        LvalueRef::bind(field_ptr!(field!(this, _M_parent).cloned(), _M_base)),
                    )
                }
            } {
                field!(this, _M_trailing_empty).write(true);
                let __rhs = {
                    let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), field!(this , _M_cur).cloned() , field!(this , _M_cur).cloned() ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                field!(this, _M_next).write(__rhs);
            } else {
                let __rhs = {
                    std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::_M_find_next ( LvalueRef::bind(field!(this , _M_parent).cloned() ) , field!(this , _M_cur).cloned() , )
                };
                field!(this, _M_next).write(__rhs);
            }
        } else {
            field!(this, _M_trailing_empty).write(false);
        }
        return LvalueRef::bind((this).clone());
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: Ptr<i8>,
}
impl std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel
{
    fn default() -> Self {
        {
            std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Sentinel { _M_end : Ptr::<i8>::null() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ , #[offset(0)] #[byte_size(16)] _M_base : std_basic_string_view_char__std_char_traits_char__ , #[offset(16)] #[byte_size(16)] _M_pattern : std_basic_string_view_char__std_char_traits_char__ , #[offset(32)] #[byte_size(16)] _M_cached_begin : std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ , }
impl std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut base_: std_basic_string_view_char__std_char_traits_char__ , mut pattern_: std_basic_string_view_char__std_char_traits_char__ , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ >::default() ); field!(this, _M_base).write((base_ ).clone() ); field!(this, _M_pattern).write((pattern_ ).clone() ); field!(this, _M_cached_begin).write(<std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator { let this = this.as_pointer(); if ! (   { std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::to_bool ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   ) { std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ :: operator_assign_6 ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) ,   { std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::_M_find_next ( LvalueRef::bind(this.clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , ) }   , ) ;
} return { let __v: Value<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , { ( *(  { std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ :: operator_deref_8 ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   ).as_pointer().upgrade().deref()  ).clone()  }) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator { let this = this.as_pointer(); { return { let __v: Value<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , { let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_1(__v.as_pointer()) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub fn _M_find_next ( this: LvalueRef<Self> , mut it_ : Ptr< i8 > , ) -> std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ { let this = this.as_pointer(); let __decomp_43 : Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new({ temporary!(__tmp_3: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = search_25.with(|v| v.as_pointer()) ; temporary!(__tmp_3, std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__tmp_3.as_pointer(), (it_ ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ); std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_const_char_ptr__class_std_basic_string_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_pattern) ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } )) ;
;
let mut __b : Ptr< i8 > =   { get_23 ( RvalueRef ::bind ( __decomp_43 .as_pointer() ) , ) }   ;
;
let mut __e : Ptr< i8 > =   { get_24 ( RvalueRef ::bind ( __decomp_43 .as_pointer() ) , ) }   ;
;
;
if (  { (__b ).clone() } != {   { std_ranges___access__End :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }    }  ) && (   { std_ranges___access__Empty :: operator_call_2_class_std_basic_string_view_char__ref ( LvalueRef::bind(empty_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_pattern) ) , ) }   ) { __b . prefix_inc () ;
__e . prefix_inc () ;
} return { let __v: Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), (__b ).clone() , (__e ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); field!(this, _M_base).write(field!(_a0, _M_base).cloned() ); field!(this, _M_pattern).write(field!(_a0, _M_pattern).cloned() ); std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::constructor_2(field_ptr!(this, _M_cached_begin), LvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pattern).write({ (*_a0.upgrade().deref()) . _M_pattern .clone() } ); std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
impl Default for std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { fn default() -> Self { { std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ { __base : <std_ranges_view_interface_std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char____ >::default() , _M_base : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pattern : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_cached_begin : <std_ranges___detail___non_propagating_cache_std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized__ >::default() , } } } }
thread_local!(
    pub static _S_arity_44: Value<i32> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Split {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_,
}
impl std_ranges_views__Split {
    pub fn operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ >,
        r_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        f_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.as_pointer();
        std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::constructor_2(__return.clone(), { ( *r_.upgrade().deref()  ).clone()  }, { ( *f_.upgrade().deref()  ).clone()  }) ;
        return;
    }
}
thread_local!(
    pub static split_45: Value<std_ranges_views__Split> =
        Rc::new(RefCell::new(<std_ranges_views__Split>::default()));
);
thread_local!(
    pub static elements_46: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_47: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_4: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d%d\n",
            ({
                let __object = equal_21.with(|v| v.as_pointer());
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        operator_literal_sv_27(Ptr::<i8>::from_string_literal(b"abc"), 3_usize)
                    }))
                );
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new({
                        operator_literal_sv_27(Ptr::<i8>::from_string_literal(b"abc"), 3_usize)
                    }))
                );
                std_ranges___equal_fn :: operator_call_2_class_std_basic_string_view_char__class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32,
            ({
                let __object = equal_21.with(|v| v.as_pointer());
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
                        operator_literal_sv_27(Ptr::<i8>::from_string_literal(b"abc"), 3_usize)
                    }))
                );
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        operator_literal_sv_27(Ptr::<i8>::from_string_literal(b"abd"), 3_usize)
                    }))
                );
                std_ranges___equal_fn :: operator_call_2_class_std_basic_string_view_char__class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32
        )
    };
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let b: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    printf!(
        b"%d\n",
        ({
            std_ranges___equal_fn :: operator_call_2_int__ref_arr3arr_int__ref_arr3arr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(equal_21.with(|v| v.as_pointer()) ) , a .decay() , b .decay() , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
        }) as i32
    );
    {
        temporary!(__tmp_9: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = equal_21.with(|v| v.as_pointer());
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_9 = Rc::new(RefCell::new({
                                operator_literal_sv_27(
                                    Ptr::<i8>::from_string_literal(b"abc"),
                                    3_usize,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_10 = Rc::new(RefCell::new({
                                temporary!(__tmp_11 = Rc::new(RefCell::new(2)));
                                std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(take_41.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , )
                            }))
                        );
                        operator_bitor_35(
                            RvalueRef::bind(__tmp_9.as_pointer()),
                            RvalueRef::bind(__tmp_10.as_pointer()),
                        )
                    }))
                );
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std_ranges___equal_fn :: operator_call_2_class_std_basic_string_view_char__class_std_basic_string_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , RvalueRef ::bind ( __tmp_12.as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32
        )
    };
    {
        temporary!(__tmp_13: Value<std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___ > = { temporary!(__tmp_14: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_13,   { let __object = split_45.with(|v| v.as_pointer()) ; temporary!(__tmp_14 = Rc::new(RefCell::new(  { operator_literal_sv_27 ( Ptr::<i8 >::from_string_literal(b"a,b,c" ) , 5_usize , ) }   ))); temporary!(__tmp_15 = Rc::new(RefCell::new(  { operator_literal_sv_27 ( Ptr::<i8 >::from_string_literal(b"," ) , 1_usize , ) }   ))); std_ranges_views__Split :: operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_ ( LvalueRef::bind(__object) , __tmp_13.as_pointer() , RvalueRef ::bind ( __tmp_14.as_pointer() ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , ) }   ) } ;
        let __begin1 : Value<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator > = Rc::new(RefCell::new(  { std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::begin ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator > = Rc::new(RefCell::new(  { std_ranges_split_view_std_basic_string_view_char__std_char_traits_char____std_basic_string_view_char__std_char_traits_char___::end ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_42(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let w : Value<std_ranges_subrange_const_char_ptr__const_char_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(  { std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   )) ;
                {
                    temporary!(__tmp_16: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    printf!(
                        b"%d",
                        ({
                            let __object = equal_21.with(|v| v.as_pointer());
                            temporary!(
                                __tmp_16 = Rc::new(RefCell::new({
                                    operator_literal_sv_27(
                                        Ptr::<i8>::from_string_literal(b"b"),
                                        1_usize,
                                    )
                                }))
                            );
                            std_ranges___equal_fn :: operator_call_2_class_std_ranges_subrange_const_char_ptr__ref_class_std_basic_string_view_char__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , LvalueRef ::bind ( w .as_pointer() ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , )
                        }) as i32
                    )
                };
            }
            std_ranges_split_view_std_basic_string_view_char___std_basic_string_view_char____Iterator :: operator_inc_5 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let i: Value<std_ranges_iota_view_long_long__long_long_> = Rc::new(RefCell::new({
        temporary!(__tmp_17: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_17 = Rc::new(RefCell::new(0_i64)));
            temporary!(__tmp_18 = Rc::new(RefCell::new(10_i64)));
            std_ranges_views__Iota::operator_call_2_long_long_long_long(
                LvalueRef::bind(iota_33.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_17.as_pointer()),
                RvalueRef::bind(__tmp_18.as_pointer()),
            )
        }
    }));
    let mut d: i128 = {
        temporary!(__tmp_19: Value<std_ranges_iota_view_long_long__long_long___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_ranges_iota_view_long_long__long_long___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_19 = Rc::new(RefCell::new({
                    std_ranges_iota_view_long_long__long_long_::end_9(LvalueRef::bind(
                        i.as_pointer(),
                    ))
                }))
            );
            temporary!(
                __tmp_20 = Rc::new(RefCell::new({
                    std_ranges_iota_view_long_long__long_long_::begin(LvalueRef::bind(
                        i.as_pointer(),
                    ))
                }))
            );
            operator_sub_30(
                LvalueRef::bind(__tmp_19.as_pointer()),
                LvalueRef::bind(__tmp_20.as_pointer()),
            )
        }
    };
    printf!(b"%d %d\n", (d > 0_i128) as i32, d as i32);
    let mut imax: u64 = <u64>::MAX;
    object!(
        j,
        std_ranges_iota_view_unsigned_long_long__unsigned_long_long_::constructor_3(0_u64, imax)
    );
    let mut size: i128 = {
        temporary!(__tmp_21: Value<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std_ranges_iota_view_unsigned_long_long__unsigned_long_long___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_21 = Rc::new(RefCell::new({
                    std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( j .as_pointer() ) , )
                }))
            );
            temporary!(
                __tmp_22 = Rc::new(RefCell::new({
                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_unsigned_long_long__unsigned_long_long__ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( j .as_pointer() ) , )
                }))
            );
            operator_sub_32(
                LvalueRef::bind(__tmp_21.as_pointer()),
                LvalueRef::bind(__tmp_22.as_pointer()),
            )
        }
    };
    printf!(
        b"%d %d\n",
        (size > 0_i128) as i32,
        (size == (imax as i128)) as i32
    );
    let mut half: i128 = (size / 2_i128) + 1_i128;
    printf!(b"%d %llu\n", (half < size) as i32, half as u64);
    0
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Elements_0_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_ranges_views__Elements_1_;
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = disable_sized_range_3.with(|_| ());
    let _ = enable_borrowed_range_4.with(|_| ());
    let _ = begin_5.with(|_| ());
    let _ = end_6.with(|_| ());
    let _ = size_7.with(|_| ());
    let _ = empty_8.with(|_| ());
    let _ = enable_view_9.with(|_| ());
    let _ = enable_view_10.with(|_| ());
    let _ = advance_11.with(|_| ());
    let _ = distance_12.with(|_| ());
    let _ = prev_13.with(|_| ());
    let _ = __is_normal_iterator_18.with(|_| ());
    let _ = __is_normal_iterator_19.with(|_| ());
    let _ = __is_normal_iterator_20.with(|_| ());
    let _ = equal_21.with(|_| ());
    let _ = _S_store_size_22.with(|_| ());
    let _ = search_25.with(|_| ());
    let _ = __is_span_28.with(|_| ());
    let _ = iota_33.with(|_| ());
    let _ = __is_empty_view_36.with(|_| ());
    let _ = __is_basic_string_view_37.with(|_| ());
    let _ = __is_iota_view_38.with(|_| ());
    let _ = _S_arity_39.with(|_| ());
    let _ = _S_has_simple_extra_args_40.with(|_| ());
    let _ = take_41.with(|_| ());
    let _ = _S_arity_44.with(|_| ());
    let _ = split_45.with(|_| ());
    let _ = elements_46.with(|_| ());
    let _ = elements_47.with(|_| ());
}
