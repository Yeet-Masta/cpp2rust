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
pub struct std_ranges___swap__Swap {}
impl std_ranges___swap__Swap {
    fn _S_noexcept_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_back_insert_iterator_class_std_vector_int____ref_class_std_back_insert_iterator_class_std_vector_int____ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_long_ref_long_ref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_int_ref_int_ref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_int_ptrref_const_int_ptrref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref_class_std_vector_class_std_basic_string_char____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class__lambda_at_ranges_algorithms_cpp_80_30__ref_class__lambda_at_ranges_algorithms_cpp_80_30__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_ref_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class__lambda_at_ranges_algorithms_cpp_84_32__ref_class__lambda_at_ranges_algorithms_cpp_84_32__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_char_ref_char_ref() -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_ranges_iota_view_char__char___Iterator_ref_struct_std_ranges_iota_view_char__char___Iterator_ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_unreachable_sentinel_t_ref_struct_std_unreachable_sentinel_t_ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_false__ref_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_false__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_true__ref_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_84_32____Iterator_true__ref()
    -> bool {
        {
            return (true) && (true);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            let tmp_: Value<i32> = Rc::new(RefCell::new((t_.read())));
            t_.write((u_.read()));
            u_.write({ (*tmp_.borrow()) });
        }
    }
}
libcc2rs::shared_static!(
    pub static swap_0: Value<std_ranges___swap__Swap> =
        Rc::new(RefCell::new(<std_ranges___swap__Swap>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_const_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<Const<Vec<i8>>> {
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
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        return ({ (t_.read()) } == { (u_.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_less {}
impl std_ranges_less {
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return ({ (t_.read()) } < { (u_.read()) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_const_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i32>>,
        u_: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        let u_ = u_.const_cast();
        {
            return ({ (t_.read()) } < { (u_.read()) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_const_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<i32>>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        let u_ = u_.as_pointer();
        {
            return ({ (t_.read()) } < { (u_.read()) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.const_cast();
        {
            return ({ (t_.read()) } < { (u_.read()) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<u64>,
        u_: RvalueRef<u64>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return ({ (t_.read()) } < { (u_.read()) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
        u_: LvalueRef<Vec<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*t_.upgrade().deref()).compare_chars((*u_.upgrade().deref()).chars()),
                    )
                }),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
        u_: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.const_cast();
        {
            return libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*t_.upgrade().deref()).compare_chars((*u_.upgrade().deref()).chars()),
                    )
                }),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<Vec<i8>>>,
        u_: LvalueRef<Vec<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        let u_ = u_.as_pointer();
        {
            return libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*t_.upgrade().deref()).compare_chars((*u_.upgrade().deref()).chars()),
                    )
                }),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<Vec<i8>>>,
        u_: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        let u_ = u_.const_cast();
        {
            return libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*t_.upgrade().deref()).compare_chars((*u_.upgrade().deref()).chars()),
                    )
                }),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___iswap__IterSwap {}
impl std_ranges___iswap__IterSwap {
    fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref_const_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        e1_: LvalueRef<RandomAccessIterator<i32>>,
        e2_: LvalueRef<RandomAccessIterator<i32>>,
    ) {
        let this = this.const_cast();
        let e1_ = e1_.as_pointer();
        let e2_ = e2_.as_pointer();
        {
            {
                std_ranges___swap__Swap::operator_call_2_int_ref_int_ref(
                    LvalueRef::bind(swap_0.with(|v| v.as_pointer())),
                    LvalueRef::bind(
                        (Indirection::indirection(((e1_).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection(((e2_).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                );
            }
        }
    }
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        e1_: RvalueRef<RandomAccessIterator<i32>>,
        e2_: LvalueRef<RandomAccessIterator<i32>>,
    ) {
        let this = this.const_cast();
        let e1_ = e1_.as_pointer();
        let e2_ = e2_.as_pointer();
        {
            {
                std_ranges___swap__Swap::operator_call_2_int_ref_int_ref(
                    LvalueRef::bind(swap_0.with(|v| v.as_pointer())),
                    LvalueRef::bind(
                        (Indirection::indirection(((e1_).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection(((e2_).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                );
            }
        }
    }
}
libcc2rs::shared_static!(
    pub static iter_swap_1: Value<std_ranges___iswap__IterSwap> =
        Rc::new(RefCell::new(<std_ranges___iswap__IterSwap>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unreachable_sentinel_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i32>>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let value = value.const_cast();
        CxxVector::push_back(
            (this.with(|__s| __s.container_.clone())).bind_lvalue(),
            (value.read()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_2(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
libcc2rs::shared_static!(
    pub static disable_sized_range_3: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static enable_borrowed_range_4: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_iota_view_char__char__ref() -> bool {
        {
            {
                return false;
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
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<CxxVector<Vec<i8>>>,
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__::begin ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                ({
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_char__char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_char__char_>,
    ) -> std_ranges_iota_view_char__char___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_iota_view_char__char_::begin(LvalueRef::bind((t_).clone()))
                });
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
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_iota_view_char__char__ref() -> bool {
        {
            {
                return false;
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
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<CxxVector<Vec<i8>>>,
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__::end ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                ({
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_char__char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_char__char_>,
    ) -> std_ranges_iota_view_char__char___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_iota_view_char__char_::end_9(LvalueRef::bind((t_).clone()))
                });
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
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).size();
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
libcc2rs::shared_static!(
    pub static begin_5: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
libcc2rs::shared_static!(
    pub static end_6: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
libcc2rs::shared_static!(
    pub static size_7: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
libcc2rs::shared_static!(
    pub static empty_8: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
libcc2rs::shared_static!(
    pub static data_9: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_char__char__ {}
libcc2rs::shared_static!(
    pub static enable_view_10: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
libcc2rs::shared_static!(
    pub static enable_view_11: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
impl std_ranges___advance_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            {
                let __n: Value<isize> = Rc::new(RefCell::new((n_ as isize)));
                AdditionAssignment::addition_assignment(
                    ((it_).clone()).bind_lvalue(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
        }
    }
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            MoveAssignable::move_assign(
                ((it_).clone()).bind_lvalue(),
                ((bound_).clone()).bind_rvalue(),
            )
            .as_pointer();
        }
    }
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<Vec<i8>>>,
        bound_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    ) {
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            MoveAssignable::move_assign(
                ((it_).clone()).bind_lvalue(),
                ((bound_).clone()).bind_rvalue(),
            )
            .as_pointer();
        }
    }
}
libcc2rs::shared_static!(
    pub static advance_12: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
impl std_ranges___distance_fn {
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        first_: LvalueRef<Const<RandomAccessIterator<i32>>>,
        last_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) -> i64 {
        let this = this.const_cast();
        let first_ = first_.const_cast();
        let last_ = last_.const_cast();
        return (({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((last_).clone()).bind_lvalue_const(),
                ((first_).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }) as i64);
    }
}
libcc2rs::shared_static!(
    pub static distance_13: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___next_fn {}
impl std_ranges___next_fn {
    pub fn operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        x_: ParameterObject<RandomAccessIterator<i32>>,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let x_ = x_.as_pointer();
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0,
                    Constructor::construct(
                        (__tmp_0.as_pointer()),
                        (((bound_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (x_ ).clone() ) , ParameterObject::bind(__tmp_0.as_pointer()) , )
            })
        };
        Constructor::construct((__return.clone()), (((x_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_3_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        x_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        bound_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    ) {
        let x_ = x_.as_pointer();
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_1,
                    Constructor::construct(
                        (__tmp_1.as_pointer()),
                        (((bound_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(advance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (x_ ).clone() ) , ParameterObject::bind(__tmp_1.as_pointer()) , )
            })
        };
        Constructor::construct((__return.clone()), (((x_).clone()).bind_rvalue(),));
        return;
    }
}
libcc2rs::shared_static!(
    pub static next_14: Value<std_ranges___next_fn> =
        Rc::new(RefCell::new(<std_ranges___next_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
libcc2rs::shared_static!(
    pub static prev_15: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
impl std_ranges_dangling {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >,
    ) {
        let _a0 = _a0.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_dangling {}
pub fn __invoke_16(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_int_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_17(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            std_ranges_less::operator_call_1_int_ref_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_18(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<Const<i32>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return ({
            std_ranges_less::operator_call_1_int_ref_const_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_19(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<i32>>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return ({
            std_ranges_less::operator_call_1_const_int_ref_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_20(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            std_ranges_equal_to::operator_call_1_int_ref_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_21(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_22(f: LvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_23(
    f: LvalueRef<std_identity>,
    args: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_const_int_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_24(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<i32>>,
    args_2: LvalueRef<Const<i32>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return ({
            std_ranges_less::operator_call_1_const_int_ref_const_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_25(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
    args: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return (({ ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) })
            as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_26(
    f: LvalueRef<std_ranges_less>,
    args_1: RvalueRef<u64>,
    args_2: RvalueRef<u64>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            std_ranges_less::operator_call_1_unsigned_long_unsigned_long(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_27(f: LvalueRef<std_identity>, args: LvalueRef<Vec<i8>>) -> LvalueRef<Vec<i8>> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_class_std_basic_string_char__ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_28(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Vec<i8>>,
    args_2: LvalueRef<Vec<i8>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            std_ranges_less :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_29(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> bool>>,
    args: LvalueRef<Vec<i8>>,
) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_30(f: LvalueRef<Ptr<FnPtr<Generic>>>, args: LvalueRef<Vec<i8>>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            reference_wrapper_operator_Call_31(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_32(f: LvalueRef<FnPtr<Generic>>, args: LvalueRef<Vec<i8>>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Vec<i8>>) -> bool>(0)
                .call(LvalueRef::bind((args).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_33(f: LvalueRef<FnPtr<fn(LvalueRef<Vec<i8>>)>>, args: LvalueRef<Vec<i8>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({ ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) });
        return;
    }
}
pub fn __invoke_34(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
    args: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return (({ ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) })
            as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_35(
    f: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> u64 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return (({ ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) })
            as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_36(
    f: LvalueRef<std_identity>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_const_class_std_basic_string_char__ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_37(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Vec<i8>>,
    args_2: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return ({
            std_ranges_less :: operator_call_1_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_38(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<Vec<i8>>>,
    args_2: LvalueRef<Vec<i8>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return ({
            std_ranges_less :: operator_call_1_const_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_39(
    f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>>,
    args: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return (({ ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) })
            as u64);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_40(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<Const<Vec<i8>>>,
    args_2: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return ({
            std_ranges_less :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    pub static __is_normal_iterator_41: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_normal_iterator_42: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reverse_iterator_43: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reverse_iterator_44: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_move_iterator_45: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub in_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
}pub fn __copy_or_move_46 ( first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
    let first_ = first_.as_pointer();
    let last_ = last_.as_pointer();
    let result_: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(result_));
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
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    ((last_).clone()).bind_lvalue_const(),
                                    ((first_).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            };
                            'loop_: while (n_ > 0_isize) {
                                'for_body: {
                                    {
                                        std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                                    }
                                    PrefixIncrement::prefix_increment(
                                        ((first_).clone()).bind_lvalue(),
                                    )
                                    .as_pointer();
                                    std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_inc_5 ( LvalueRef::bind(result_ .as_pointer() ) , ) ;
                                }
                                n_.prefix_dec();
                            }
                        }
                        return {
                            let __v: Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                Constructor::construct(
                                    (field_ptr!(__v.as_pointer(), in_)),
                                    (((first_).clone()).bind_rvalue(),),
                                );
                                (field_ptr!(__v.as_pointer(), out))
                                    .write((*result_.borrow()).clone());
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___copy_fn {}
impl std_ranges___copy_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (__tmp_2.as_pointer()),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_3,
                    Constructor::construct(
                        (__tmp_3.as_pointer()),
                        (((last_).clone()).bind_rvalue(),)
                    )
                );
                __copy_or_move_46(
                    ParameterObject::bind(__tmp_2.as_pointer()),
                    ParameterObject::bind(__tmp_3.as_pointer()),
                    (result_).clone(),
                )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static copy_47: Value<std_ranges___copy_fn> =
        Rc::new(RefCell::new(<std_ranges___copy_fn>::default()));
);
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, i_: ParameterObject<RandomAccessIterator<i32> >, s_: ParameterObject<RandomAccessIterator<i32> >, ) { let i_ = i_.as_pointer(); let s_ = s_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); Constructor::construct((field_ptr!(this, _M_begin)), (((i_ ).clone()).bind_rvalue(),)) ;
Constructor::construct((field_ptr!(this, _M_end)), (((s_ ).clone()).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
libcc2rs::shared_static!(
    static _S_store_size_48: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_
{}
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_ { pub  fn constructor_1(this: Ptr<Self>, mut _a0: u64 , ) { } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(8)] _M_begin : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_end : RandomAccessIterator<i32> , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_ , }
impl Upcast<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__> for std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ {  fn upcast(__p: Ptr< std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > ) -> Ptr< std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_> for std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ > ) -> Ptr< std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_>(offset_of_field!(std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_, __base))) } }
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(RandomAccessIterator::default() ); field!(this, _M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i32> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , _M_begin) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i32> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , _M_end) ).bind_lvalue_const(),)) ;
return ;
;
} }
pub fn get_49(
    __return: Ptr<RandomAccessIterator<i32>>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ = r_.as_pointer();
    {
        ({
            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((r_ ).clone()) , __return.clone() , )
        });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn get_50(
    __return: Ptr<RandomAccessIterator<i32>>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ = r_.as_pointer();
    {
        ({
            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((r_ ).clone()) , __return.clone() , )
        });
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___find_if_fn {}
impl std_ranges___find_if_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        first_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        pred_: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> bool>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> bool>> =
            Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        )) && (!(({
            __invoke_29(
                LvalueRef::bind(pred_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_27(
                            LvalueRef::bind(proj_.as_pointer()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                        )
                    })
                    .as_pointer(),
                ),
            )
        }) as bool))
        {
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_algorithms_cpp_80_30__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        first_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        pred_: Ptr<FnPtr<Generic>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<Ptr<FnPtr<Generic>>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        )) && (!(({
            __invoke_30(
                LvalueRef::bind(pred_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_27(
                            LvalueRef::bind(proj_.as_pointer()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                        )
                    })
                    .as_pointer(),
                ),
            )
        }) as bool))
        {
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        r_: LvalueRef<CxxVector<Vec<i8>>>,
        pred_: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> bool>,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let pred_: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> bool>> =
            Rc::new(RefCell::new(pred_));
        {
            temporary!(__tmp_4: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_4, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_4.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_5, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_5.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_ ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_4.as_pointer()) , ParameterObject::bind(__tmp_5.as_pointer()) , { (*pred_.borrow()) .move_from()  } , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static find_if_51: Value<std_ranges___find_if_fn> =
        Rc::new(RefCell::new(<std_ranges___find_if_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub in1: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub in2: RandomAccessIterator<i32>,
}
impl std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, in1).write(RandomAccessIterator::default() ); field!(this, in2).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___mismatch_fn {}
impl std_ranges___mismatch_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , pred_ : std_ranges_equal_to , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) && (({
            __invoke_20(
                LvalueRef::bind(pred_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_16(
                            LvalueRef::bind(proj1_.as_pointer()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first1_).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(
                    ({
                        __invoke_16(
                            LvalueRef::bind(proj2_.as_pointer()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first2_).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                        )
                    })
                    .as_pointer(),
                ),
            )
        }) as bool)
        {
            PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
        }
        return {
            let __v: Value<std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in1)),
                    (((first1_).clone()).bind_rvalue(),),
                );
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in2)),
                    (((first2_).clone()).bind_rvalue(),),
                );
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_6,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_6.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_7,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_7.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_8,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_8.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_9,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_9.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___mismatch_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_6.as_pointer()) , ParameterObject::bind(__tmp_7.as_pointer()) , ParameterObject::bind(__tmp_8.as_pointer()) , ParameterObject::bind(__tmp_9.as_pointer()) , pred_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static mismatch_52: Value<std_ranges___mismatch_fn> =
        Rc::new(RefCell::new(<std_ranges___mismatch_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___search_fn {}
impl std_ranges___search_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , pred_ : std_ranges_equal_to , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        if (Cpp17EqualityComparable::is_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) || (Cpp17EqualityComparable::is_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) {
            {
                temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_10, Constructor::construct((__tmp_10.as_pointer()), (((first1_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_11, Constructor::construct((__tmp_11.as_pointer()), (((first1_ ).clone()).bind_lvalue_const(),)) )) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        'loop_: while true {
            'loop_: while true {
                if Cpp17EqualityComparable::is_equal(
                    ((first1_).clone()).bind_lvalue_const(),
                    ((last1_).clone()).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        return {
                            let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_12, Constructor::construct((__tmp_12.as_pointer()), (((first1_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_13, Constructor::construct((__tmp_13.as_pointer()), (((first1_ ).clone()).bind_lvalue_const(),)) )) ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    };
                }
                if ({
                    __invoke_20(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj1_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first1_).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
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
                }) {
                    break;
                }
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            }
            object!(cur1_, (RandomAccessIterator<i32>), |cur1_| {
                Constructor::construct((cur1_.clone()), (((first1_).clone()).bind_lvalue_const(),))
            });
            object!(cur2_, (RandomAccessIterator<i32>), |cur2_| {
                Constructor::construct((cur2_.clone()), (((first2_).clone()).bind_lvalue_const(),))
            });
            'loop_: while true {
                if Cpp17EqualityComparable::is_equal(
                    (PrefixIncrement::prefix_increment((cur2_.as_pointer()).bind_lvalue())
                        .as_pointer())
                    .bind_lvalue_const(),
                    ((last2_).clone()).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        return {
                            let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_14, Constructor::construct((__tmp_14.as_pointer()), (((first1_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_15, Constructor::construct((__tmp_15.as_pointer()), ((PrefixIncrement::prefix_increment((cur1_ .as_pointer() ).bind_lvalue()).as_pointer() ).bind_lvalue_const(),)) )) ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    };
                }
                if Cpp17EqualityComparable::is_equal(
                    (PrefixIncrement::prefix_increment((cur1_.as_pointer()).bind_lvalue())
                        .as_pointer())
                    .bind_lvalue_const(),
                    ((last1_).clone()).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        return {
                            let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_16, Constructor::construct((__tmp_16.as_pointer()), ((cur1_ .as_pointer() ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_17, Constructor::construct((__tmp_17.as_pointer()), ((cur1_ .as_pointer() ).bind_lvalue_const(),)) )) ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    };
                }
                if !(({
                    __invoke_20(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj1_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (cur1_.as_pointer()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj2_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (cur2_.as_pointer()).bind_lvalue_const(),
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
                    PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue())
                        .as_pointer();
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: RvalueRef<CxxVector<i32> >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_18,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_18.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_19,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_19.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_20,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_20.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_21,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_21.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___search_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_18.as_pointer()) , ParameterObject::bind(__tmp_19.as_pointer()) , ParameterObject::bind(__tmp_20.as_pointer()) , ParameterObject::bind(__tmp_21.as_pointer()) , pred_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static search_53: Value<std_ranges___search_fn> =
        Rc::new(RefCell::new(<std_ranges___search_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___adjacent_find_fn {}
impl std_ranges___adjacent_find_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_ranges_equal_to(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        pred_: std_ranges_equal_to,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        if Cpp17EqualityComparable::is_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
            return;
        }
        object!(next_, (RandomAccessIterator<i32>), |next_| {
            Constructor::construct((next_.clone()), (((first_).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (PrefixIncrement::prefix_increment((next_.as_pointer()).bind_lvalue()).as_pointer())
                .bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    __invoke_20(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first_).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (next_.as_pointer()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                }) {
                    Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
                    return;
                }
            }
            CopyAssignable::copy_assign(
                ((first_).clone()).bind_lvalue(),
                (next_.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        Constructor::construct((__return.clone()), ((next_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_struct_std_identity_struct_std_ranges_equal_to(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut pred_: std_ranges_equal_to,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_22,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_22.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_23,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_23.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___adjacent_find_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_ranges_equal_to ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_22.as_pointer()) , ParameterObject::bind(__tmp_23.as_pointer()) , pred_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static adjacent_find_54: Value<std_ranges___adjacent_find_fn> =
        Rc::new(RefCell::new(<std_ranges___adjacent_find_fn>::default()));
);
pub fn __make_comp_proj_55(
    comp_: LvalueRef<std_ranges_less>,
    proj_: LvalueRef<std_identity>,
) -> FnPtr<Generic> {
    let comp_ = comp_.as_pointer();
    let proj_ = proj_.as_pointer();
    return lambda!(
        Generic,
        {
            let comp_: Ptr<std_ranges_less> = (comp_).clone();
            let proj_: Ptr<std_identity> = (proj_).clone();
        },
        |lhs_: LvalueRef<i32>, rhs_: LvalueRef<i32>| -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.as_pointer();
            return ({
                __invoke_17(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<Vec<i8>>, rhs_: LvalueRef<Vec<i8>>| -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.as_pointer();
            return ({
                __invoke_28(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_27(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_27(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<Vec<i8>>, rhs_: LvalueRef<Const<Vec<i8>>>| -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.const_cast();
            return ({
                __invoke_37(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_27(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_36(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<Const<Vec<i8>>>, rhs_: LvalueRef<Vec<i8>>| -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.as_pointer();
            return ({
                __invoke_38(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_36(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_27(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<i32>, rhs_: LvalueRef<Const<i32>>| -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.const_cast();
            return ({
                __invoke_18(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_23(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<Const<i32>>, rhs_: LvalueRef<i32>| -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.as_pointer();
            return ({
                __invoke_19(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_23(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<Const<Vec<i8>>>, rhs_: LvalueRef<Const<Vec<i8>>>| -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.const_cast();
            return ({
                __invoke_40(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_36(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_36(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            });
        },
        |lhs_: LvalueRef<Const<i32>>, rhs_: LvalueRef<Const<i32>>| -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.const_cast();
            return ({
                __invoke_24(
                    LvalueRef::bind((comp_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_23(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_23(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            });
        }
    );
}
pub fn __make_comp_proj_56(
    comp_: LvalueRef<std_ranges_less>,
    proj_: LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
) -> FnPtr<Generic> {
    let comp_ = comp_.as_pointer();
    let proj_ = proj_.as_pointer();
    return lambda!(
        Generic,
        {
            let comp_: Ptr<std_ranges_less> = (comp_).clone();
            let proj_: Ptr<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>> = (proj_).clone();
        },
        |lhs_: LvalueRef<Vec<i8>>, rhs_: LvalueRef<Vec<i8>>| -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.as_pointer();
            return {
                temporary!(__tmp_24: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_25: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_24 = Rc::new(RefCell::new(
                            ({
                                __invoke_25(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((lhs_).clone()),
                                )
                            })
                        ))
                    );
                    temporary!(
                        __tmp_25 = Rc::new(RefCell::new(
                            ({
                                __invoke_25(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((rhs_).clone()),
                                )
                            })
                        ))
                    );
                    __invoke_26(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_24.as_pointer()),
                        RvalueRef::bind(__tmp_25.as_pointer()),
                    )
                })
            };
        },
        |lhs_: LvalueRef<Vec<i8>>, rhs_: LvalueRef<Const<Vec<i8>>>| -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.const_cast();
            return {
                temporary!(__tmp_26: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_27: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_26 = Rc::new(RefCell::new(
                            ({
                                __invoke_25(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((lhs_).clone()),
                                )
                            })
                        ))
                    );
                    temporary!(
                        __tmp_27 = Rc::new(RefCell::new(
                            ({
                                __invoke_35(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((rhs_).clone()),
                                )
                            })
                        ))
                    );
                    __invoke_26(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_26.as_pointer()),
                        RvalueRef::bind(__tmp_27.as_pointer()),
                    )
                })
            };
        },
        |lhs_: LvalueRef<Const<Vec<i8>>>, rhs_: LvalueRef<Vec<i8>>| -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.as_pointer();
            return {
                temporary!(__tmp_28: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_29: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_28 = Rc::new(RefCell::new(
                            ({
                                __invoke_35(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((lhs_).clone()),
                                )
                            })
                        ))
                    );
                    temporary!(
                        __tmp_29 = Rc::new(RefCell::new(
                            ({
                                __invoke_25(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((rhs_).clone()),
                                )
                            })
                        ))
                    );
                    __invoke_26(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_28.as_pointer()),
                        RvalueRef::bind(__tmp_29.as_pointer()),
                    )
                })
            };
        },
        |lhs_: LvalueRef<Const<Vec<i8>>>, rhs_: LvalueRef<Const<Vec<i8>>>| -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.const_cast();
            return {
                temporary!(__tmp_30: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_31: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_30 = Rc::new(RefCell::new(
                            ({
                                __invoke_35(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((lhs_).clone()),
                                )
                            })
                        ))
                    );
                    temporary!(
                        __tmp_31 = Rc::new(RefCell::new(
                            ({
                                __invoke_35(
                                    LvalueRef::bind((proj_).clone()),
                                    LvalueRef::bind((rhs_).clone()),
                                )
                            })
                        ))
                    );
                    __invoke_26(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_30.as_pointer()),
                        RvalueRef::bind(__tmp_31.as_pointer()),
                    )
                })
            };
        }
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__ {
    #[offset(0)]
    #[byte_size(1)]
    pub in_: std_ranges_dangling,
    #[offset(0)]
    #[byte_size(1)]
    pub fun: FnPtr<fn(LvalueRef<Vec<i8>>)>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ { #[offset(0)] #[byte_size(16)] pub in_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator , #[offset(0)] #[byte_size(1)] pub fun : FnPtr<fn(LvalueRef<Vec<i8> >,)> , }
impl std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ { pub  fn constructor_1(this: Ptr<Self>, ) { std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_1(field_ptr!(this, in_)) ;
field!(this, fun).write(FnPtr::<fn(LvalueRef<Vec<i8> >,)>::new ( | x: LvalueRef<Vec<i8> >, | { { let x = x.as_pointer(); {let __s = (Ptr::<i8 >::from_string_literal(b"!" ) ).to_c_bytes(); x.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} ;
} } ) ); } pub fn to_std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15___2_struct_std_ranges_dangling_class__lambda_at_ranges_algorithms_cpp_81_15_ ( this: RvalueRef<Self> , ) -> std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__ { let this = this.as_pointer(); return { let __v: Value<std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); { std_ranges_dangling::constructor_2_1(field_ptr!(__v.as_pointer(), in_), RvalueRef::bind(field_ptr!(this , in_) )) ;
(field_ptr!(__v.as_pointer(), fun)).write((*this .upgrade().deref()) . fun .move_from() ) ;
} ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___for_each_fn {}
impl std_ranges___for_each_fn {
    pub fn operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_ ( this: LvalueRef<Const<Self>> , first_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator , last_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator , f_ : FnPtr<fn(LvalueRef<Vec<i8> >,)> , proj_ : std_identity , ) -> std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__{
        let this = this.const_cast();
        let first_ : Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >  = Rc::new(RefCell::new(first_)) ;
        let last_ : Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >  = Rc::new(RefCell::new(last_)) ;
        let f_: Value<FnPtr<fn(LvalueRef<Vec<i8>>)>> = Rc::new(RefCell::new(f_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while !({
            operator_eq_57(
                LvalueRef::bind(first_.as_pointer()),
                LvalueRef::bind(last_.as_pointer()),
            )
        }) {
            'for_body: {
                ({
                    __invoke_33 ( LvalueRef ::bind ( f_ .as_pointer() ) , LvalueRef ::bind ( (( { __invoke_27 ( LvalueRef ::bind ( proj_ .as_pointer() ) , LvalueRef ::bind ( (( { std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator :: operator_deref ( LvalueRef::bind(first_ .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ).as_pointer() ) , )
                });
            }
            std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator :: operator_inc_8 ( LvalueRef::bind(first_ .as_pointer() ) , ) ;
        }
        return std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ { in_ : ((*first_.borrow()) ).clone() , fun : (*f_.borrow()) .move_from() , } ;
    }
    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >,
        f_: FnPtr<fn(LvalueRef<Vec<i8>>)>,
        mut proj_: std_identity,
    ) -> std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15__
    {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_: Value<FnPtr<fn(LvalueRef<Vec<i8>>)>> = Rc::new(RefCell::new(f_));
        return {
            temporary!(__tmp_32: Value<std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_ranges_in_fun_result_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30____Iterator___lambda_at_ranges_algorithms_cpp_81_15__::to_std_ranges_in_fun_result_std_ranges_dangling___lambda_at_ranges_algorithms_cpp_81_15___2_struct_std_ranges_dangling_class__lambda_at_ranges_algorithms_cpp_81_15_ ( RvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(( { std_ranges___for_each_fn :: operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30____Iterator_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_ ( LvalueRef::bind((( this ) ).clone()) , ( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) } ) , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) } ) , { (*f_.borrow()) .move_from()  } , proj_ , ) } ) )))) , )
            })
        };
    }
}
libcc2rs::shared_static!(
    pub static for_each_58: Value<std_ranges___for_each_fn> =
        Rc::new(RefCell::new(<std_ranges___for_each_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub in1: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub in2: RandomAccessIterator<i32>,
    #[offset(16)]
    #[byte_size(8)]
    pub out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___replace_fn {}
impl std_ranges___replace_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_int_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        old_value_: LvalueRef<Const<i32>>,
        new_value_: LvalueRef<Const<i32>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let old_value_ = old_value_.const_cast();
        let new_value_ = new_value_.const_cast();
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    (({
                        __invoke_16(
                            LvalueRef::bind(proj_.as_pointer()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                        )
                    })
                    .as_pointer()
                    .read())
                } == { (old_value_.read()) })
                {
                    (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .write((new_value_.read()));
                }
            }
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_int_int_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        old_value_: LvalueRef<Const<i32>>,
        new_value_: LvalueRef<Const<i32>>,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let old_value_ = old_value_.const_cast();
        let new_value_ = new_value_.const_cast();
        {
            temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_33,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_33.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_34,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_34.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___replace_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_int_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_33.as_pointer()) , ParameterObject::bind(__tmp_34.as_pointer()) , LvalueRef ::bind ( (old_value_ ).clone() ) , LvalueRef ::bind ( (new_value_ ).clone() ) , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static replace_59: Value<std_ranges___replace_fn> =
        Rc::new(RefCell::new(<std_ranges___replace_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___replace_if_fn {}
impl std_ranges___replace_if_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        pred_: FnPtr<fn(i32) -> bool>,
        new_value_: LvalueRef<Const<i32>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let new_value_ = new_value_.const_cast();
        let pred_: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    __invoke_21(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first_).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                }) {
                    (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .write((new_value_.read()));
                }
            }
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        pred_: FnPtr<fn(i32) -> bool>,
        new_value_: LvalueRef<Const<i32>>,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let new_value_ = new_value_.const_cast();
        let pred_: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred_));
        {
            temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_35,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_35.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_36,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_36.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___replace_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_ ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_35.as_pointer()) , ParameterObject::bind(__tmp_36.as_pointer()) , { (*pred_.borrow()) .move_from()  } , LvalueRef ::bind ( (new_value_ ).clone() ) , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static replace_if_60: Value<std_ranges___replace_if_fn> =
        Rc::new(RefCell::new(<std_ranges___replace_if_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___generate_fn {}
impl std_ranges___generate_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class__lambda_at_ranges_algorithms_cpp_47_18_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        gen__: FnPtr<fn() -> i32>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let gen__: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(gen__));
        'loop_: while NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                let __rhs = ({ __invoke_22(LvalueRef::bind(gen__.as_pointer())) });
                (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .write(__rhs);
            }
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_class__lambda_at_ranges_algorithms_cpp_47_18_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        gen__: FnPtr<fn() -> i32>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let gen__: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(gen__));
        {
            temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_37,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_37.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_38,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_38.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___generate_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class__lambda_at_ranges_algorithms_cpp_47_18_ ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_37.as_pointer()) , ParameterObject::bind(__tmp_38.as_pointer()) , { (*gen__.borrow()) .move_from()  } , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static generate_61: Value<std_ranges___generate_fn> =
        Rc::new(RefCell::new(<std_ranges___generate_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___reverse_fn {}
impl std_ranges___reverse_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        object!(i_, (RandomAccessIterator<i32>), |i_| {
            temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_39,
                    Constructor::construct(
                        (__tmp_39.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_40,
                    Constructor::construct(
                        (__tmp_40.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , i_.clone() , ParameterObject::bind(__tmp_39.as_pointer()) , ParameterObject::bind(__tmp_40.as_pointer()) , )
            })
        });
        object!(tail_, (RandomAccessIterator<i32>), |tail_| {
            Constructor::construct((tail_.clone()), ((i_.as_pointer()).bind_lvalue_const(),))
        });
        {
            if NotEqualComparable::is_not_equal(
                ((first_).clone()).bind_lvalue_const(),
                ((last_).clone()).bind_lvalue_const(),
            ) {
                PrefixDecrement::prefix_decrement((tail_.as_pointer()).bind_lvalue()).as_pointer();
                'loop_: while LessThanComparable::is_less(
                    ((first_).clone()).bind_lvalue_const(),
                    (tail_.as_pointer()).bind_lvalue_const(),
                ) {
                    std_ranges___iswap__IterSwap :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(iter_swap_1.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first_ ).clone() ) , LvalueRef ::bind ( tail_ .as_pointer() ) , ) ;
                    PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue())
                        .as_pointer();
                    PrefixDecrement::prefix_decrement((tail_.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
            }
            Constructor::construct((__return.clone()), ((i_.as_pointer()).bind_rvalue(),));
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static reverse_62: Value<std_ranges___reverse_fn> =
        Rc::new(RefCell::new(<std_ranges___reverse_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___push_heap_fn {}
impl std_ranges___push_heap_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_41,
                    Constructor::construct(
                        (__tmp_41.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_42,
                    Constructor::construct(
                        (__tmp_42.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_41.as_pointer()) , ParameterObject::bind(__tmp_42.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_43,
                    Constructor::construct(
                        (__tmp_43.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_44,
                    Constructor::construct(
                        (__tmp_44.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                push_heap_63(
                    ParameterObject::bind(__tmp_43.as_pointer()),
                    ParameterObject::bind(__tmp_44.as_pointer()),
                    ({
                        __make_comp_proj_55(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
}
libcc2rs::shared_static!(
    pub static push_heap_64: Value<std_ranges___push_heap_fn> =
        Rc::new(RefCell::new(<std_ranges___push_heap_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___pop_heap_fn {}
impl std_ranges___pop_heap_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_45,
                    Constructor::construct(
                        (__tmp_45.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_46,
                    Constructor::construct(
                        (__tmp_46.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_45.as_pointer()) , ParameterObject::bind(__tmp_46.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_47: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_47,
                    Constructor::construct(
                        (__tmp_47.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_48,
                    Constructor::construct(
                        (__tmp_48.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                pop_heap_65(
                    ParameterObject::bind(__tmp_47.as_pointer()),
                    ParameterObject::bind(__tmp_48.as_pointer()),
                    ({
                        __make_comp_proj_55(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_49,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_49.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_50,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_50.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___pop_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_49.as_pointer()) , ParameterObject::bind(__tmp_50.as_pointer()) , comp_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static pop_heap_66: Value<std_ranges___pop_heap_fn> =
        Rc::new(RefCell::new(<std_ranges___pop_heap_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___make_heap_fn {}
impl std_ranges___make_heap_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_51: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_52: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_51,
                    Constructor::construct(
                        (__tmp_51.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_52,
                    Constructor::construct(
                        (__tmp_52.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_51.as_pointer()) , ParameterObject::bind(__tmp_52.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_53: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_53,
                    Constructor::construct(
                        (__tmp_53.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_54,
                    Constructor::construct(
                        (__tmp_54.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                make_heap_67(
                    ParameterObject::bind(__tmp_53.as_pointer()),
                    ParameterObject::bind(__tmp_54.as_pointer()),
                    ({
                        __make_comp_proj_55(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_55,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_55.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_56,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_56.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___make_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_55.as_pointer()) , ParameterObject::bind(__tmp_56.as_pointer()) , comp_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static make_heap_68: Value<std_ranges___make_heap_fn> =
        Rc::new(RefCell::new(<std_ranges___make_heap_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___sort_heap_fn {}
impl std_ranges___sort_heap_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_57,
                    Constructor::construct(
                        (__tmp_57.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_58,
                    Constructor::construct(
                        (__tmp_58.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_57.as_pointer()) , ParameterObject::bind(__tmp_58.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_59: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_59,
                    Constructor::construct(
                        (__tmp_59.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_60,
                    Constructor::construct(
                        (__tmp_60.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                sort_heap_69(
                    ParameterObject::bind(__tmp_59.as_pointer()),
                    ParameterObject::bind(__tmp_60.as_pointer()),
                    ({
                        __make_comp_proj_55(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
}
libcc2rs::shared_static!(
    pub static sort_heap_70: Value<std_ranges___sort_heap_fn> =
        Rc::new(RefCell::new(<std_ranges___sort_heap_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___sort_fn {}
impl std_ranges___sort_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        first_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        comp_: std_ranges_less,
        proj_: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>> =
            Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<Vec<i8>>), |lasti_| {
            temporary!(__tmp_61: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_61,
                    Constructor::construct(
                        (__tmp_61.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_62,
                    Constructor::construct(
                        (__tmp_62.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_61.as_pointer()) , ParameterObject::bind(__tmp_62.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_63: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_63,
                    Constructor::construct(
                        (__tmp_63.as_pointer()),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_64,
                    Constructor::construct(
                        (__tmp_64.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                sort_71(
                    ParameterObject::bind(__tmp_63.as_pointer()),
                    ParameterObject::bind(__tmp_64.as_pointer()),
                    ({
                        __make_comp_proj_56(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        first_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<Vec<i8>>), |lasti_| {
            temporary!(__tmp_65: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_66: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_65,
                    Constructor::construct(
                        (__tmp_65.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_66,
                    Constructor::construct(
                        (__tmp_66.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_65.as_pointer()) , ParameterObject::bind(__tmp_66.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_67: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_68: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_67,
                    Constructor::construct(
                        (__tmp_67.as_pointer()),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_68,
                    Constructor::construct(
                        (__tmp_68.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                sort_72(
                    ParameterObject::bind(__tmp_67.as_pointer()),
                    ParameterObject::bind(__tmp_68.as_pointer()),
                    ({
                        __make_comp_proj_55(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        r_: LvalueRef<CxxVector<Vec<i8>>>,
        mut comp_: std_ranges_less,
        proj_: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let proj_: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>> =
            Rc::new(RefCell::new(proj_));
        {
            temporary!(__tmp_69: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_70: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_69, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_69.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_70, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_70.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_ ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_69.as_pointer()) , ParameterObject::bind(__tmp_70.as_pointer()) , comp_ , { (*proj_.borrow()) .move_from()  } , )
            })
        };
        return;
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        r_: LvalueRef<CxxVector<Vec<i8>>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_71: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_72: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_71, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_71.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_72, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_72.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_ranges_less_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_71.as_pointer()) , ParameterObject::bind(__tmp_72.as_pointer()) , comp_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static sort_73: Value<std_ranges___sort_fn> =
        Rc::new(RefCell::new(<std_ranges___sort_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___partial_sort_fn {}
impl std_ranges___partial_sort_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        middle_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let middle_ = middle_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        if Cpp17EqualityComparable::is_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((middle_).clone()).bind_lvalue_const(),
        ) {
            {
                temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_73,
                        Constructor::construct(
                            (__tmp_73.as_pointer()),
                            (((first_).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_74,
                        Constructor::construct(
                            (__tmp_74.as_pointer()),
                            (((last_).clone()).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , __return.clone() , ParameterObject::bind(__tmp_73.as_pointer()) , ParameterObject::bind(__tmp_74.as_pointer()) , )
                })
            };
            return;
        }
        {
            temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_75,
                        Constructor::construct(
                            (__tmp_75.as_pointer()),
                            (((first_).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_76,
                        Constructor::construct(
                            (__tmp_76.as_pointer()),
                            (((middle_).clone()).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___make_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(make_heap_68.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_75.as_pointer()) , ParameterObject::bind(__tmp_76.as_pointer()) , { (*comp_.borrow())  } , { (*proj_.borrow())  } , )
                });
            }
        };
        object!(
            i_,
            (RandomAccessIterator<i32>),
            |i_| Constructor::construct((i_.clone()), (((middle_).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (i_.as_pointer()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    __invoke_17(
                        LvalueRef::bind(comp_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (i_.as_pointer()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first_).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                }) {
                    {
                        temporary!(__tmp_77: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({
                                temporary!(
                                    __tmp_77,
                                    Constructor::construct(
                                        (__tmp_77.as_pointer()),
                                        (((first_).clone()).bind_lvalue_const(),)
                                    )
                                );
                                temporary!(
                                    __tmp_78,
                                    Constructor::construct(
                                        (__tmp_78.as_pointer()),
                                        (((middle_).clone()).bind_lvalue_const(),)
                                    )
                                );
                                std_ranges___pop_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(pop_heap_66.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_77.as_pointer()) , ParameterObject::bind(__tmp_78.as_pointer()) , { (*comp_.borrow())  } , { (*proj_.borrow())  } , )
                            });
                        }
                    };
                    {
                        temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(__tmp_79, {
                                let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                Subtraction::subtraction(
                                    (__tmp_79.as_pointer()),
                                    ((middle_).clone()).bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            });
                            std_ranges___iswap__IterSwap :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(iter_swap_1.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_79.as_pointer() ) , LvalueRef ::bind ( i_ .as_pointer() ) , )
                        })
                    };
                    {
                        temporary!(__tmp_80: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_81: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __v: Value<RandomAccessIterator<i32>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({
                                temporary!(
                                    __tmp_80,
                                    Constructor::construct(
                                        (__tmp_80.as_pointer()),
                                        (((first_).clone()).bind_lvalue_const(),)
                                    )
                                );
                                temporary!(
                                    __tmp_81,
                                    Constructor::construct(
                                        (__tmp_81.as_pointer()),
                                        (((middle_).clone()).bind_lvalue_const(),)
                                    )
                                );
                                std_ranges___push_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(push_heap_64.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_80.as_pointer()) , ParameterObject::bind(__tmp_81.as_pointer()) , { (*comp_.borrow())  } , { (*proj_.borrow())  } , )
                            });
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((i_.as_pointer()).bind_lvalue()).as_pointer();
        }
        {
            temporary!(__tmp_82: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_83: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(
                        __tmp_82,
                        Constructor::construct(
                            (__tmp_82.as_pointer()),
                            (((first_).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_83,
                        Constructor::construct(
                            (__tmp_83.as_pointer()),
                            (((middle_).clone()).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___sort_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(sort_heap_70.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_82.as_pointer()) , ParameterObject::bind(__tmp_83.as_pointer()) , { (*comp_.borrow())  } , { (*proj_.borrow())  } , )
                });
            }
        };
        Constructor::construct((__return.clone()), ((i_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        middle_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let middle_ = middle_.as_pointer();
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_84: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_84,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_84.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_85,
                    Constructor::construct(
                        (__tmp_85.as_pointer()),
                        (((middle_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_86,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_86.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___partial_sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_84.as_pointer()) , ParameterObject::bind(__tmp_85.as_pointer()) , ParameterObject::bind(__tmp_86.as_pointer()) , comp_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static partial_sort_74: Value<std_ranges___partial_sort_fn> =
        Rc::new(RefCell::new(<std_ranges___partial_sort_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___nth_element_fn {}
impl std_ranges___nth_element_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        nth_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let nth_ = nth_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_87: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_87,
                    Constructor::construct(
                        (__tmp_87.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_88,
                    Constructor::construct(
                        (__tmp_88.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_87.as_pointer()) , ParameterObject::bind(__tmp_88.as_pointer()) , )
            })
        });
        {
            temporary!(__tmp_89: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_91: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_89,
                    Constructor::construct(
                        (__tmp_89.as_pointer()),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_90,
                    Constructor::construct(
                        (__tmp_90.as_pointer()),
                        (((nth_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_91,
                    Constructor::construct(
                        (__tmp_91.as_pointer()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                nth_element_75(
                    ParameterObject::bind(__tmp_89.as_pointer()),
                    ParameterObject::bind(__tmp_90.as_pointer()),
                    ParameterObject::bind(__tmp_91.as_pointer()),
                    ({
                        __make_comp_proj_55(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    }),
                )
            })
        };
        Constructor::construct((__return.clone()), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        nth_: ParameterObject<RandomAccessIterator<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let nth_ = nth_.as_pointer();
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_92: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_93: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_94: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_92,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_92.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_93,
                    Constructor::construct(
                        (__tmp_93.as_pointer()),
                        (((nth_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_94,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_94.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___nth_element_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_92.as_pointer()) , ParameterObject::bind(__tmp_93.as_pointer()) , ParameterObject::bind(__tmp_94.as_pointer()) , comp_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static nth_element_76: Value<std_ranges___nth_element_fn> =
        Rc::new(RefCell::new(<std_ranges___nth_element_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___lower_bound_fn {}
impl std_ranges___lower_bound_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        value_: LvalueRef<Const<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let value_ = value_.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        let mut len_: i64 = ({
            std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(distance_13.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first_ ).clone() ) , LvalueRef ::bind ( (last_ ).clone() ) , )
        });
        'loop_: while (len_ > 0_i64) {
            let mut half_: i64 = (len_ / 2_i64);
            object!(middle_, (RandomAccessIterator<i32>), |middle_| {
                Constructor::construct((middle_.clone()), (((first_).clone()).bind_lvalue_const(),))
            });
            std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( middle_ .as_pointer() ) , half_ , ) ;
            if ({
                __invoke_18(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (middle_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind((value_).clone()),
                )
            }) {
                CopyAssignable::copy_assign(
                    ((first_).clone()).bind_lvalue(),
                    (middle_.as_pointer()).bind_lvalue_const(),
                )
                .as_pointer();
                PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
                len_ = ((len_ - half_) - 1_i64);
            } else {
                len_ = half_;
            }
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
}
libcc2rs::shared_static!(
    pub static lower_bound_77: Value<std_ranges___lower_bound_fn> =
        Rc::new(RefCell::new(<std_ranges___lower_bound_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___upper_bound_fn {}
impl std_ranges___upper_bound_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        value_: LvalueRef<Const<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let value_ = value_.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        let mut len_: i64 = ({
            std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(distance_13.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first_ ).clone() ) , LvalueRef ::bind ( (last_ ).clone() ) , )
        });
        'loop_: while (len_ > 0_i64) {
            let mut half_: i64 = (len_ / 2_i64);
            object!(middle_, (RandomAccessIterator<i32>), |middle_| {
                Constructor::construct((middle_.clone()), (((first_).clone()).bind_lvalue_const(),))
            });
            std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( middle_ .as_pointer() ) , half_ , ) ;
            if ({
                __invoke_19(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind((value_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (middle_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                len_ = half_;
            } else {
                CopyAssignable::copy_assign(
                    ((first_).clone()).bind_lvalue(),
                    (middle_.as_pointer()).bind_lvalue_const(),
                )
                .as_pointer();
                PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
                len_ = ((len_ - half_) - 1_i64);
            }
        }
        Constructor::construct((__return.clone()), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<CxxVector<i32>>,
        value_: LvalueRef<Const<i32>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let value_ = value_.const_cast();
        {
            temporary!(__tmp_95: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_96: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_95,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_95.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_96,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_96.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___upper_bound_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind((( this ) ).clone()) , __return.clone() , ParameterObject::bind(__tmp_95.as_pointer()) , ParameterObject::bind(__tmp_96.as_pointer()) , LvalueRef ::bind ( (value_ ).clone() ) , comp_ , proj_ , )
            })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static upper_bound_78: Value<std_ranges___upper_bound_fn> =
        Rc::new(RefCell::new(<std_ranges___upper_bound_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___equal_range_fn {}
impl std_ranges___equal_range_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , value_: LvalueRef<Const<i32 >>, comp_ : std_ranges_less , proj_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let value_ = value_.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        let mut len_: i64 = ({
            std_ranges___distance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(distance_13.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first_ ).clone() ) , LvalueRef ::bind ( (last_ ).clone() ) , )
        });
        'loop_: while (len_ > 0_i64) {
            let mut half_: i64 = (len_ / 2_i64);
            object!(middle_, (RandomAccessIterator<i32>), |middle_| {
                Constructor::construct((middle_.clone()), (((first_).clone()).bind_lvalue_const(),))
            });
            std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( middle_ .as_pointer() ) , half_ , ) ;
            if ({
                __invoke_18(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (middle_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind((value_).clone()),
                )
            }) {
                CopyAssignable::copy_assign(
                    ((first_).clone()).bind_lvalue(),
                    (middle_.as_pointer()).bind_lvalue_const(),
                )
                .as_pointer();
                PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
                len_ = ((len_ - half_) - 1_i64);
            } else if ({
                __invoke_19(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind((value_).clone()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (middle_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                len_ = half_;
            } else {
                object!(left_, (RandomAccessIterator<i32>), |left_| {
                    temporary!(__tmp_97: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_98: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_97,
                            Constructor::construct(
                                (__tmp_97.as_pointer()),
                                (((first_).clone()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_98,
                            Constructor::construct(
                                (__tmp_98.as_pointer()),
                                ((middle_.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___lower_bound_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(lower_bound_77.with(|v| v.as_pointer()) ) , left_.clone() , ParameterObject::bind(__tmp_97.as_pointer()) , ParameterObject::bind(__tmp_98.as_pointer()) , LvalueRef ::bind ( (value_ ).clone() ) , { (*comp_.borrow())  } , { (*proj_.borrow())  } , )
                    })
                });
                std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_12.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first_ ).clone() ) , len_ , ) ;
                object!(right_, (RandomAccessIterator<i32>), |right_| {
                    temporary!(__tmp_99: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_99,
                            Constructor::construct(
                                (__tmp_99.as_pointer()),
                                ((PrefixIncrement::prefix_increment(
                                    (middle_.as_pointer()).bind_lvalue()
                                )
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_100,
                            Constructor::construct(
                                (__tmp_100.as_pointer()),
                                (((first_).clone()).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___upper_bound_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(upper_bound_78.with(|v| v.as_pointer()) ) , right_.clone() , ParameterObject::bind(__tmp_99.as_pointer()) , ParameterObject::bind(__tmp_100.as_pointer()) , LvalueRef ::bind ( (value_ ).clone() ) , { (*comp_.borrow())  } , { (*proj_.borrow())  } , )
                    })
                });
                {
                    temporary!(__tmp_101: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_102: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    return {
                        let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_101, Constructor::construct((__tmp_101.as_pointer()), ((left_ .as_pointer() ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_102, Constructor::construct((__tmp_102.as_pointer()), ((right_ .as_pointer() ).bind_lvalue_const(),)) )) ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                };
            }
        }
        {
            temporary!(__tmp_103: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_104: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_103, Constructor::construct((__tmp_103.as_pointer()), (((first_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_104, Constructor::construct((__tmp_104.as_pointer()), (((first_ ).clone()).bind_lvalue_const(),)) )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, value_: LvalueRef<Const<i32 >>, mut comp_ : std_ranges_less , mut proj_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let value_ = value_.const_cast();
        {
            temporary!(__tmp_105: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_106: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_105,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_105.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_106,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_106.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___equal_range_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_105.as_pointer()) , ParameterObject::bind(__tmp_106.as_pointer()) , LvalueRef ::bind ( (value_ ).clone() ) , comp_ , proj_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static equal_range_79: Value<std_ranges___equal_range_fn> =
        Rc::new(RefCell::new(<std_ranges___equal_range_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___merge_fn {}
impl std_ranges___merge_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , comp_ : std_ranges_less , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let result_: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(result_));
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) {
            if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            } else {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(result_.as_pointer()),
            );
        }
        let copy1_ : Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = { temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_108: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(( { temporary!(__tmp_107, Constructor::construct((__tmp_107.as_pointer()), (((first1_ ).clone()).bind_rvalue(),)) ); temporary!(__tmp_108, Constructor::construct((__tmp_108.as_pointer()), (((last1_ ).clone()).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(copy_47.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_107.as_pointer()) , ParameterObject::bind(__tmp_108.as_pointer()) , { ((*result_.borrow()) ).clone()  } , ) } ) )) } ;
        let copy2_ : Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = { temporary!(__tmp_109: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_110: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(( { temporary!(__tmp_109, Constructor::construct((__tmp_109.as_pointer()), (((first2_ ).clone()).bind_rvalue(),)) ); temporary!(__tmp_110, Constructor::construct((__tmp_110.as_pointer()), (((last2_ ).clone()).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(copy_47.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_109.as_pointer()) , ParameterObject::bind(__tmp_110.as_pointer()) , { ((*copy1_.borrow()) . out ).clone()  } , ) } ) )) } ;
        return {
            let __v: Value<std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in1)),
                    ((field_ptr!(copy1_.as_pointer(), in_)).bind_rvalue(),),
                );
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in2)),
                    ((field_ptr!(copy2_.as_pointer(), in_)).bind_rvalue(),),
                );
                (field_ptr!(__v.as_pointer(), out)).write(((*copy2_.borrow()).out).clone());
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_111: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_112: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_113: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_114: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_111,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_111.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_112,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_112.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_113,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_113.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_114,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_114.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___merge_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_111.as_pointer()) , ParameterObject::bind(__tmp_112.as_pointer()) , ParameterObject::bind(__tmp_113.as_pointer()) , ParameterObject::bind(__tmp_114.as_pointer()) , (result_ ).clone() , comp_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static merge_80: Value<std_ranges___merge_fn> =
        Rc::new(RefCell::new(<std_ranges___merge_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___includes_fn {}
impl std_ranges___includes_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        first1_: ParameterObject<RandomAccessIterator<i32>>,
        last1_: ParameterObject<RandomAccessIterator<i32>>,
        first2_: ParameterObject<RandomAccessIterator<i32>>,
        last2_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj1_: std_identity,
        proj2_: std_identity,
    ) -> bool {
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) {
            if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                return false;
            } else if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
            }) {
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            } else {
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            }
        }
        return Cpp17EqualityComparable::is_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        );
    }
    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r1_: LvalueRef<CxxVector<i32>>,
        r2_: RvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_115: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_116: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_117: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_115,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_115.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_116,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_116.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_117,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_117.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_118,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_118.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___includes_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_115.as_pointer()) , ParameterObject::bind(__tmp_116.as_pointer()) , ParameterObject::bind(__tmp_117.as_pointer()) , ParameterObject::bind(__tmp_118.as_pointer()) , comp_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static includes_81: Value<std_ranges___includes_fn> =
        Rc::new(RefCell::new(<std_ranges___includes_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___set_union_fn {}
impl std_ranges___set_union_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , comp_ : std_ranges_less , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let result_: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(result_));
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) {
            if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            } else if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            } else {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(result_.as_pointer()),
            );
        }
        let copy1_ : Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = { temporary!(__tmp_119: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_120: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(( { temporary!(__tmp_119, Constructor::construct((__tmp_119.as_pointer()), (((first1_ ).clone()).bind_rvalue(),)) ); temporary!(__tmp_120, Constructor::construct((__tmp_120.as_pointer()), (((last1_ ).clone()).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(copy_47.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_119.as_pointer()) , ParameterObject::bind(__tmp_120.as_pointer()) , { ((*result_.borrow()) ).clone()  } , ) } ) )) } ;
        let copy2_ : Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = { temporary!(__tmp_121: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_122: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(( { temporary!(__tmp_121, Constructor::construct((__tmp_121.as_pointer()), (((first2_ ).clone()).bind_rvalue(),)) ); temporary!(__tmp_122, Constructor::construct((__tmp_122.as_pointer()), (((last2_ ).clone()).bind_rvalue(),)) ); std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(copy_47.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_121.as_pointer()) , ParameterObject::bind(__tmp_122.as_pointer()) , { ((*copy1_.borrow()) . out ).clone()  } , ) } ) )) } ;
        return {
            let __v: Value<std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in1)),
                    ((field_ptr!(copy1_.as_pointer(), in_)).bind_rvalue(),),
                );
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in2)),
                    ((field_ptr!(copy2_.as_pointer(), in_)).bind_rvalue(),),
                );
                (field_ptr!(__v.as_pointer(), out)).write(((*copy2_.borrow()).out).clone());
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_123: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_124: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_125: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_126: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_123,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_123.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_124,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_124.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_125,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_125.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_126,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_126.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___set_union_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_123.as_pointer()) , ParameterObject::bind(__tmp_124.as_pointer()) , ParameterObject::bind(__tmp_125.as_pointer()) , ParameterObject::bind(__tmp_126.as_pointer()) , (result_ ).clone() , comp_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static set_union_82: Value<std_ranges___set_union_fn> =
        Rc::new(RefCell::new(<std_ranges___set_union_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___set_intersection_fn {}
impl std_ranges___set_intersection_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , comp_ : std_ranges_less , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let result_: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(result_));
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) {
            if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
            }) {
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            } else if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            } else {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(result_.as_pointer()),
                );
            }
        }
        object!(last1i_, (RandomAccessIterator<i32>), |last1i_| {
            temporary!(__tmp_127: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_128: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_127,
                    Constructor::construct(
                        (__tmp_127.as_pointer()),
                        (((first1_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_128,
                    Constructor::construct(
                        (__tmp_128.as_pointer()),
                        (((last1_).clone()).bind_rvalue(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , last1i_.clone() , ParameterObject::bind(__tmp_127.as_pointer()) , ParameterObject::bind(__tmp_128.as_pointer()) , )
            })
        });
        object!(last2i_, (RandomAccessIterator<i32>), |last2i_| {
            temporary!(__tmp_129: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_130: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_129,
                    Constructor::construct(
                        (__tmp_129.as_pointer()),
                        (((first2_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_130,
                    Constructor::construct(
                        (__tmp_130.as_pointer()),
                        (((last2_).clone()).bind_rvalue(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , last2i_.clone() , ParameterObject::bind(__tmp_129.as_pointer()) , ParameterObject::bind(__tmp_130.as_pointer()) , )
            })
        });
        return {
            let __v: Value<std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in1)),
                    ((last1i_.as_pointer()).bind_rvalue(),),
                );
                Constructor::construct(
                    (field_ptr!(__v.as_pointer(), in2)),
                    ((last2i_.as_pointer()).bind_rvalue(),),
                );
                (field_ptr!(__v.as_pointer(), out)).write((*result_.borrow()).clone());
            };
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_131: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_132: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_133: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_134: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_131,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_131.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_132,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_132.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_133,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_133.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_134,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_134.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___set_intersection_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_131.as_pointer()) , ParameterObject::bind(__tmp_132.as_pointer()) , ParameterObject::bind(__tmp_133.as_pointer()) , ParameterObject::bind(__tmp_134.as_pointer()) , (result_ ).clone() , comp_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static set_intersection_83: Value<std_ranges___set_intersection_fn> =
        Rc::new(RefCell::new(<std_ranges___set_intersection_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___set_difference_fn {}
impl std_ranges___set_difference_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i32> > , last1_ : ParameterObject<RandomAccessIterator<i32> > , first2_ : ParameterObject<RandomAccessIterator<i32> > , last2_ : ParameterObject<RandomAccessIterator<i32> > , result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , comp_ : std_ranges_less , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let result_: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(result_));
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) && (NotEqualComparable::is_not_equal(
            ((first2_).clone()).bind_lvalue_const(),
            ((last2_).clone()).bind_lvalue_const(),
        )) {
            if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(result_.as_pointer()),
                );
            } else if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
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
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj1_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first1_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            } else {
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
                PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue()).as_pointer();
            }
        }
        {
            temporary!(__tmp_135: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_136: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_135,
                    Constructor::construct(
                        (__tmp_135.as_pointer()),
                        (((first1_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_136,
                    Constructor::construct(
                        (__tmp_136.as_pointer()),
                        (((last1_).clone()).bind_rvalue(),)
                    )
                );
                std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int___ ( LvalueRef::bind(copy_47.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_135.as_pointer()) , ParameterObject::bind(__tmp_136.as_pointer()) , { ((*result_.borrow()) ).clone()  } , )
            });
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: LvalueRef<CxxVector<i32> >, r2_: LvalueRef<CxxVector<i32> >, mut result_ : std_back_insert_iterator_std_vector_int__std_allocator_int___ , mut comp_ : std_ranges_less , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_back_insert_iterator_std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_137: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_138: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_139: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_140: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_137,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_137.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_138,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_138.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_139,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_139.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_140,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_140.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___set_difference_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_137.as_pointer()) , ParameterObject::bind(__tmp_138.as_pointer()) , ParameterObject::bind(__tmp_139.as_pointer()) , ParameterObject::bind(__tmp_140.as_pointer()) , (result_ ).clone() , comp_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static set_difference_84: Value<std_ranges___set_difference_fn> =
        Rc::new(RefCell::new(<std_ranges___set_difference_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___clamp_fn {}
impl std_ranges___clamp_fn {
    pub fn operator_call_1_int_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        val_: LvalueRef<Const<i32>>,
        lo_: LvalueRef<Const<i32>>,
        hi_: LvalueRef<Const<i32>>,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        let val_ = val_.const_cast();
        let lo_ = lo_.const_cast();
        let hi_ = hi_.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        let proj_val_: Ptr<i32> = ({
            __invoke_23(
                LvalueRef::bind(proj_.as_pointer()),
                LvalueRef::bind((val_).clone()),
            )
        })
        .const_cast();
        if ({
            __invoke_24(
                LvalueRef::bind(comp_.as_pointer()),
                LvalueRef::bind((proj_val_).clone()),
                LvalueRef::bind(
                    ({
                        __invoke_23(
                            LvalueRef::bind(proj_.as_pointer()),
                            LvalueRef::bind((lo_).clone()),
                        )
                    })
                    .const_cast(),
                ),
            )
        }) {
            return LvalueRef::bind((lo_).clone());
        } else if ({
            __invoke_24(
                LvalueRef::bind(comp_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_23(
                            LvalueRef::bind(proj_.as_pointer()),
                            LvalueRef::bind((hi_).clone()),
                        )
                    })
                    .const_cast(),
                ),
                LvalueRef::bind((proj_val_).clone()),
            )
        }) {
            return LvalueRef::bind((hi_).clone());
        } else {
            return LvalueRef::bind((val_).clone());
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static clamp_85: Value<std_ranges___clamp_fn> =
        Rc::new(RefCell::new(<std_ranges___clamp_fn>::default()));
);
libcc2rs::shared_static!(
    static __ptr_to_nonvolatile_86: Value<bool> = Rc::new(RefCell::new((false) && (!(false))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___lexicographical_compare_fn {}
impl std_ranges___lexicographical_compare_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        first1_: ParameterObject<RandomAccessIterator<i32>>,
        last1_: ParameterObject<RandomAccessIterator<i32>>,
        first2_: ParameterObject<RandomAccessIterator<i32>>,
        last2_: ParameterObject<RandomAccessIterator<i32>>,
        comp_: std_ranges_less,
        proj1_: std_identity,
        proj2_: std_identity,
    ) -> bool {
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let first2_ = first2_.as_pointer();
        let last2_ = last2_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        {
            {
                let mut sized_iters_: bool = ((true) && (true));
                {
                    let mut use_memcmp_: bool =
                        ((false) && (false) && (false) && ((true) || (false)) && (true) && (true));
                    {}
                }
                'loop_: while (NotEqualComparable::is_not_equal(
                    ((first1_).clone()).bind_lvalue_const(),
                    ((last1_).clone()).bind_lvalue_const(),
                )) && (NotEqualComparable::is_not_equal(
                    ((first2_).clone()).bind_lvalue_const(),
                    ((last2_).clone()).bind_lvalue_const(),
                )) {
                    'for_body: {
                        if ({
                            __invoke_17(
                                LvalueRef::bind(comp_.as_pointer()),
                                LvalueRef::bind(
                                    ({
                                        __invoke_16(
                                            LvalueRef::bind(proj1_.as_pointer()),
                                            LvalueRef::bind(
                                                (Indirection::indirection(
                                                    ((first1_).clone()).bind_lvalue_const(),
                                                ))
                                                .as_pointer(),
                                            ),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_16(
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
                        }) {
                            return true;
                        }
                        if ({
                            __invoke_17(
                                LvalueRef::bind(comp_.as_pointer()),
                                LvalueRef::bind(
                                    ({
                                        __invoke_16(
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
                                LvalueRef::bind(
                                    ({
                                        __invoke_16(
                                            LvalueRef::bind(proj1_.as_pointer()),
                                            LvalueRef::bind(
                                                (Indirection::indirection(
                                                    ((first1_).clone()).bind_lvalue_const(),
                                                ))
                                                .as_pointer(),
                                            ),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        }) {
                            return false;
                        }
                    }
                    {
                        PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue())
                            .as_pointer();
                        &(PrefixIncrement::prefix_increment(((first2_).clone()).bind_lvalue())
                            .as_pointer())
                    };
                }
                return (Cpp17EqualityComparable::is_equal(
                    ((first1_).clone()).bind_lvalue_const(),
                    ((last1_).clone()).bind_lvalue_const(),
                )) && (NotEqualComparable::is_not_equal(
                    ((first2_).clone()).bind_lvalue_const(),
                    ((last2_).clone()).bind_lvalue_const(),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_identity_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r1_: LvalueRef<CxxVector<i32>>,
        r2_: LvalueRef<CxxVector<i32>>,
        mut comp_: std_ranges_less,
        mut proj1_: std_identity,
        mut proj2_: std_identity,
    ) -> bool {
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_141: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_142: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_143: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_144: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_141,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_141.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_142,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_142.as_pointer(),
                        LvalueRef::bind((r1_).clone()),
                    )
                );
                temporary!(
                    __tmp_143,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_143.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                temporary!(
                    __tmp_144,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_144.as_pointer(),
                        LvalueRef::bind((r2_).clone()),
                    )
                );
                std_ranges___lexicographical_compare_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_141.as_pointer()) , ParameterObject::bind(__tmp_142.as_pointer()) , ParameterObject::bind(__tmp_143.as_pointer()) , ParameterObject::bind(__tmp_144.as_pointer()) , comp_ , proj1_ , proj2_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static lexicographical_compare_89: Value<std_ranges___lexicographical_compare_fn> = Rc::new(
        RefCell::new(<std_ranges___lexicographical_compare_fn>::default()),
    );
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    pub in_: RandomAccessIterator<i32>,
    #[offset(8)]
    pub found: bool,
}
impl std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, in_).write(RandomAccessIterator::default() ); field!(this, found).write(false ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___next_permutation_fn {}
impl std_ranges___next_permutation_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , comp_ : std_ranges_less , proj_ : std_identity , ) -> std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        if Cpp17EqualityComparable::is_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            return {
                let __v: Value<std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    Constructor::construct(
                        (field_ptr!(__v.as_pointer(), in_)),
                        (((first_).clone()).bind_rvalue(),),
                    );
                    (field_ptr!(__v.as_pointer(), found)).write(false);
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        object!(
            i_,
            (RandomAccessIterator<i32>),
            |i_| Constructor::construct((i_.clone()), (((first_).clone()).bind_lvalue_const(),))
        );
        PrefixIncrement::prefix_increment((i_.as_pointer()).bind_lvalue()).as_pointer();
        if Cpp17EqualityComparable::is_equal(
            (i_.as_pointer()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            return {
                let __v: Value<std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    Constructor::construct(
                        (field_ptr!(__v.as_pointer(), in_)),
                        ((i_.as_pointer()).bind_rvalue(),),
                    );
                    (field_ptr!(__v.as_pointer(), found)).write(false);
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        object!(lasti_, (RandomAccessIterator<i32>), |lasti_| {
            temporary!(__tmp_145: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_146: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_145,
                    Constructor::construct(
                        (__tmp_145.as_pointer()),
                        (((first_).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_146,
                    Constructor::construct(
                        (__tmp_146.as_pointer()),
                        (((last_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(next_14.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_145.as_pointer()) , ParameterObject::bind(__tmp_146.as_pointer()) , )
            })
        });
        CopyAssignable::copy_assign(
            (i_.as_pointer()).bind_lvalue(),
            (lasti_.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        PrefixDecrement::prefix_decrement((i_.as_pointer()).bind_lvalue()).as_pointer();
        'loop_: while true {
            object!(ii_, (RandomAccessIterator<i32>), |ii_| {
                Constructor::construct((ii_.clone()), ((i_.as_pointer()).bind_lvalue_const(),))
            });
            PrefixDecrement::prefix_decrement((i_.as_pointer()).bind_lvalue()).as_pointer();
            if ({
                __invoke_17(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (i_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_16(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (ii_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) {
                object!(
                    j_,
                    (RandomAccessIterator<i32>),
                    |j_| Constructor::construct(
                        (j_.clone()),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                'loop_: while !(({
                    __invoke_17(
                        LvalueRef::bind(comp_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (i_.as_pointer()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_16(
                                    LvalueRef::bind(proj_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (PrefixDecrement::prefix_decrement(
                                                (j_.as_pointer()).bind_lvalue(),
                                            )
                                            .as_pointer())
                                            .bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                }) as bool)
                {}
                std_ranges___iswap__IterSwap :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(iter_swap_1.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( i_ .as_pointer() ) , LvalueRef ::bind ( j_ .as_pointer() ) , ) ;
                {
                    temporary!(__tmp_147: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_148: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(
                                __tmp_147,
                                Constructor::construct(
                                    (__tmp_147.as_pointer()),
                                    ((ii_.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_148,
                                Constructor::construct(
                                    (__tmp_148.as_pointer()),
                                    (((last_).clone()).bind_lvalue_const(),)
                                )
                            );
                            std_ranges___reverse_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(reverse_62.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_147.as_pointer()) , ParameterObject::bind(__tmp_148.as_pointer()) , )
                        });
                    }
                };
                return {
                    let __v: Value<std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        Constructor::construct(
                            (field_ptr!(__v.as_pointer(), in_)),
                            ((lasti_.as_pointer()).bind_rvalue(),),
                        );
                        (field_ptr!(__v.as_pointer(), found)).write(true);
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
            if Cpp17EqualityComparable::is_equal(
                (i_.as_pointer()).bind_lvalue_const(),
                ((first_).clone()).bind_lvalue_const(),
            ) {
                {
                    temporary!(__tmp_149: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_150: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(
                                __tmp_149,
                                Constructor::construct(
                                    (__tmp_149.as_pointer()),
                                    (((first_).clone()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_150,
                                Constructor::construct(
                                    (__tmp_150.as_pointer()),
                                    (((last_).clone()).bind_lvalue_const(),)
                                )
                            );
                            std_ranges___reverse_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(reverse_62.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_149.as_pointer()) , ParameterObject::bind(__tmp_150.as_pointer()) , )
                        });
                    }
                };
                return {
                    let __v: Value<std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        Constructor::construct(
                            (field_ptr!(__v.as_pointer(), in_)),
                            ((lasti_.as_pointer()).bind_rvalue(),),
                        );
                        (field_ptr!(__v.as_pointer(), found)).write(false);
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, mut comp_ : std_ranges_less , mut proj_ : std_identity , ) -> std_ranges_in_found_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_151: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_152: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_151,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_151.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_152,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_6.with(|v| v.as_pointer())),
                        __tmp_152.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___next_permutation_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_151.as_pointer()) , ParameterObject::bind(__tmp_152.as_pointer()) , comp_ , proj_ , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static next_permutation_90: Value<std_ranges___next_permutation_fn> =
        Rc::new(RefCell::new(<std_ranges___next_permutation_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<Generic>,
}
impl std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(lambda!(Generic, {}, |x: LvalueRef<Vec<i8>>| -> bool {
            let x = x.as_pointer();
            return (((*x.upgrade().deref()).len() - 1) > 3_usize);
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<Generic>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<Generic>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>,
}
impl std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(LvalueRef<Const<Vec<i8>>>) -> usize>::new(
            |s: LvalueRef<Const<Vec<i8>>>| -> usize {
                {
                    let s = s.const_cast();
                    return ((*s.upgrade().deref()).len() - 1);
                }
            },
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        t_: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
    ) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_char_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
struct std_ranges_iota_view_char__char___Sentinel {
    #[offset(0)]
    _M_bound: i8,
}
impl std_ranges_iota_view_char__char___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_char__char___Sentinel {
    fn default() -> Self {
        { std_ranges_iota_view_char__char___Sentinel { _M_bound: 0_i8 } }
    }
}
pub fn operator_eq_91(
    x_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({ (x_.with(|__s| __s._M_value) as i32) } == { (y_.with(|__s| __s._M_value) as i32) });
}
pub fn operator_cmp_92(
    x_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_char__char___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(x_.with(|__s| __s._M_value) as i32),
        &(y_.with(|__s| __s._M_value) as i32),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
struct std_ranges_iota_view_char__char___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_char_,
    #[offset(0)]
    _M_value: i8,
}
impl Upcast<std_ranges___detail___iota_view_iter_cat_char_>
    for std_ranges_iota_view_char__char___Iterator
{
    fn upcast(
        __p: Ptr<std_ranges_iota_view_char__char___Iterator>,
    ) -> Ptr<std_ranges___detail___iota_view_iter_cat_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_iota_view_char__char___Iterator>
    for std_ranges___detail___iota_view_iter_cat_char_
{
    fn downcast(
        __p: Ptr<std_ranges___detail___iota_view_iter_cat_char_>,
    ) -> Ptr<std_ranges_iota_view_char__char___Iterator> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_iota_view_char__char___Iterator>(offset_of_field!(
                std_ranges_iota_view_char__char___Iterator,
                __base
            ))
        })
    }
}
impl std_ranges_iota_view_char__char___Iterator {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value_: i8) {
        field!(this, __base).write(<std_ranges___detail___iota_view_iter_cat_char_>::default());
        field!(this, _M_value).write(value_);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return this.with(|__s| __s._M_value);
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_char__char___Iterator> {
        let this = this.as_pointer();
        field!(this, _M_value).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ranges_iota_view_char__char___Iterator {
    type DifferenceType = i32;
    type ValueType = i8;
    type Pointer = ();
    type Reference = i8;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_iota_view_char__char___Iterator {
    fn default() -> Self {
        {
            std_ranges_iota_view_char__char___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_char_>::default(),
                _M_value: 0_i8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_ranges_iota_view_char__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_iota_view_char__char__,
    #[offset(0)]
    _M_value: i8,
    #[offset(1)]
    _M_bound: i8,
}
impl Upcast<std_ranges_view_interface_std_ranges_iota_view_char__char__>
    for std_ranges_iota_view_char__char_
{
    fn upcast(
        __p: Ptr<std_ranges_iota_view_char__char_>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_iota_view_char__char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_iota_view_char__char_>
    for std_ranges_view_interface_std_ranges_iota_view_char__char__
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_ranges_iota_view_char__char__>,
    ) -> Ptr<std_ranges_iota_view_char__char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_iota_view_char__char_>(offset_of_field!(
                std_ranges_iota_view_char__char_,
                __base
            ))
        })
    }
}
impl std_ranges_iota_view_char__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: i8, mut bound_: i8) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_iota_view_char__char__>::default());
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
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_char__char___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_char__char___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_char__char___Iterator::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s._M_value),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_char__char___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_char__char___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_char__char___Iterator::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s._M_bound),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Default for std_ranges_iota_view_char__char_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_char__char_ {
                __base: <std_ranges_view_interface_std_ranges_iota_view_char__char__>::default(),
                _M_value: 0_i8,
                _M_bound: 0_i8,
            }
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
    pub fn operator_call_2_char_char(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i8>,
        f_: RvalueRef<i8>,
    ) -> std_ranges_iota_view_char__char_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        let f_ = f_.as_pointer();
        return {
            let __v: Value<std_ranges_iota_view_char__char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_char__char_::constructor_3(
                __v.as_pointer(),
                (e_.read()),
                (f_.read()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
libcc2rs::shared_static!(
    pub static iota_93: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<Generic> >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<Generic> , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ > , r_: LvalueRef<CxxVector<Vec<i8>> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_153: Value<std_ranges_views__Filter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Filter :: operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_80_30__ref ( LvalueRef::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(<std_ranges_views__Filter >::default() )))) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_154: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_ranges_views__Transform :: operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_84_32__ref ( LvalueRef::bind(temporary!(__tmp_154 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ) } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32___
{}
pub fn operator_bitor_96(
    __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >,
    r_: LvalueRef<CxxVector<Vec<i8>>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}pub fn operator_bitor_97 ( r_: LvalueRef<CxxVector<Vec<i8>> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return ({
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub fn operator_call_1_class__lambda_at_ranges_algorithms_cpp_80_30_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<Generic> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub fn operator_call_1_class__lambda_at_ranges_algorithms_cpp_84_32_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ { }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<Vec<i8>> >, ) { let t_ = t_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); field!(this, _M_r).write(((t_ ).clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , #[offset(0)] #[byte_size(8)] _M_r : Ptr< CxxVector<Vec<i8>> > , }
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______> for std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn upcast(__p: Ptr< std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > ) -> Ptr< std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____>(offset_of_field!(std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base))) } }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub fn begin ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( this .with(|__s| __s . _M_r .clone()) ) , ) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( this .with(|__s| __s . _M_r .clone()) ) , ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    #[offset(0)]
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let other_ = other_.as_pointer(); field!(this, _M_offset).write(( - 1_i32 as i64 ) ); assign!(*this  = RvalueRef(other_ )) ;
} pub fn _M_has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( this .with(|__s| __s . _M_offset ) >= 0_i64 ) ;
} pub fn _M_get ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , r_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } { temporary!(__tmp_155: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let __n: Value<isize> = Rc::new(RefCell::new((( this .with(|__s| __s . _M_offset ) as isize ) ))); Addition::addition((__return.clone()), (temporary!(__tmp_155, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_155.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} } ;
return ;
;
} pub fn _M_set ( this: LvalueRef<Self> , r_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, it_: LvalueRef<Const<RandomAccessIterator<Vec<i8>> >>, ) { let this = this.as_pointer(); let r_ = r_.as_pointer(); let it_ = it_.const_cast(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } { temporary!(__tmp_157: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = ( ( match (temporary!(__tmp_157, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_157.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) ),) { (tmp_156_,) => { {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((it_ ).clone()).bind_lvalue_const(), ((tmp_156_ ).clone()).bind_lvalue_const()); __r.as_pointer().read()} } } ) as i64 ) ;
field!(this , _M_offset) .write( __rhs ) } ;
} }
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.as_pointer(); let other_ = other_.as_pointer(); field!(this , _M_offset) .write( other_.with(|__s| __s . _M_offset ) ) ;
field!(other_, _M_offset) .write( ( - 1_i32 as i64 ) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
{ return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub fn operator_eq_57(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
struct std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<Vec<i8>> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ > , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______> for std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator > ) -> Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ {  fn downcast(__p: Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > ) -> Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator, __base))) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ > , current_: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator > { let this = this.as_pointer(); { temporary!(__tmp_159: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_160: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_158: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((field_ptr!(this , _M_current) ).bind_lvalue(), (temporary!(__tmp_158, ( { temporary!(__tmp_159, Constructor::construct((__tmp_159.as_pointer()), ((PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ).bind_rvalue(),)) ); temporary!(__tmp_160, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_160.as_pointer() , LvalueRef ::bind ( field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_algorithms_cpp_80_30__ ( LvalueRef::bind(find_if_51.with(|v| v.as_pointer()) ) , __tmp_158.as_pointer() , ParameterObject::bind(__tmp_159.as_pointer()) , ParameterObject::bind(__tmp_160.as_pointer()) , ( { ref_98 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } ) )).bind_rvalue()).as_pointer() } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = RandomAccessIterator<Vec<i8>> ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(0)] #[byte_size(1)] _M_pred : std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ , #[offset(8)] #[byte_size(8)] _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___> for std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ > ) -> Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ > ) -> Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__, __base))) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , pred_: FnPtr<Generic> , ) { let pred_ : Value<FnPtr<Generic> >  = Rc::new(RefCell::new(pred_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__::constructor_3(field_ptr!(this, _M_pred), RvalueRef::bind(pred_ .as_pointer() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { let this = this.as_pointer(); if ( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::_M_has_value ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) } ) { { temporary!(__tmp_161: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_161, ( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , __tmp_161.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_, (RandomAccessIterator<Vec<i8>> ), |it_| { temporary!(__tmp_162: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_163: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_162, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_162.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); temporary!(__tmp_163, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_163.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_algorithms_cpp_80_30__ ( LvalueRef::bind(find_if_51.with(|v| v.as_pointer()) ) , it_.clone() , ParameterObject::bind(__tmp_162.as_pointer()) , ParameterObject::bind(__tmp_163.as_pointer()) , ( { ref_98 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_80_30__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } )  }); ;
;
( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::_M_set ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , LvalueRef ::bind ( it_ .as_pointer() ) , ) } ) ;
{ temporary!(__tmp_164: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_164, Constructor::construct((__tmp_164.as_pointer()), ((it_ .as_pointer() ).bind_rvalue(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator { let this = this.as_pointer(); { { temporary!(__tmp_165: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_80_30____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_165, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_165.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pred).write({ (*_a0.upgrade().deref()) . _M_pred .clone() } ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
libcc2rs::shared_static!(
    pub static _S_arity_99: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_100: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Filter {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>
    for std_ranges_views__Filter
{
    fn upcast(
        __p: Ptr<std_ranges_views__Filter>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Filter>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>,
    ) -> Ptr<std_ranges_views__Filter> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Filter>(offset_of_field!(
                std_ranges_views__Filter,
                __base
            ))
        })
    }
}
impl std_ranges_views__Filter {
    pub fn operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_80_30__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ >,
        r_: LvalueRef<CxxVector<Vec<i8>>>,
        p_: LvalueRef<Const<FnPtr<Generic>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let p_ = p_.const_cast();
        std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__::constructor_2(__return.clone(), { let __v: Value<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*p_.upgrade().deref()) .copy_from()  }) ;
        return;
    }
}
libcc2rs::shared_static!(
    pub static filter_101: Value<std_ranges_views__Filter> =
        Rc::new(RefCell::new(<std_ranges_views__Filter>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<Vec<i8>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<Vec<i8>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
pub fn operator_eq_102(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_103(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        __normal_iterator_operator_Spaceship_104(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<Vec<i8>> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ > , current_: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_false_ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return ( { __invoke_34 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) } ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_105(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        __normal_iterator_operator_Spaceship_104(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<Vec<i8>> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32_____iter_cat_true_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__>::null() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return ( { __invoke_39 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_true_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___> for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ > ) -> Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , fun_: FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > , ) { let fun_ : Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_algorithms_cpp_84_32__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_166: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_166, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_166.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_167: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_167, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_167.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
libcc2rs::shared_static!(
    pub static _S_arity_106: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_107: Value<bool> = Rc::new(RefCell::new(true));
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
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_>
    for std_ranges_views__Transform
{
    fn upcast(
        __p: Ptr<std_ranges_views__Transform>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Transform>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_>,
    ) -> Ptr<std_ranges_views__Transform> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Transform>(offset_of_field!(
                std_ranges_views__Transform,
                __base
            ))
        })
    }
}
impl std_ranges_views__Transform {
    pub fn operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_ranges_algorithms_cpp_84_32__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<i8>> >, f_: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
libcc2rs::shared_static!(
    pub static transform_108: Value<std_ranges_views__Transform> =
        Rc::new(RefCell::new(<std_ranges_views__Transform>::default()));
);
libcc2rs::shared_static!(
    pub static elements_109: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
libcc2rs::shared_static!(
    pub static elements_110: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn test_b_4_111() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 1, 4, 2,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(a, (CxxVector<i32>), |a| CxxVector::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 6,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, (CxxVector<i32>), |b| CxxVector::construct(
        (b.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([2, 4, 5,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(o, (CxxVector<i32>), |o| CxxVector::construct(
        (o.clone()),
        ()
    ));
    std_ranges___merge_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(merge_80.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( b .as_pointer() ) , ( { back_inserter_2 ( LvalueRef ::bind ( o .as_pointer() ) , ) } ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*o.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*o.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            printf!(b"%d ", x);
        }
    }
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    std_ranges___set_union_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(set_union_82.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( b .as_pointer() ) , ( { back_inserter_2 ( LvalueRef ::bind ( o .as_pointer() ) , ) } ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    std_ranges___set_intersection_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(set_intersection_83.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( b .as_pointer() ) , ( { back_inserter_2 ( LvalueRef ::bind ( o .as_pointer() ) , ) } ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    std_ranges___set_difference_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_class_std_back_insert_iterator_class_std_vector_int____struct_std_ranges_less_struct_std_identity_struct_std_identity ( LvalueRef::bind(set_difference_84.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( b .as_pointer() ) , ( { back_inserter_2 ( LvalueRef ::bind ( o .as_pointer() ) , ) } ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , ) ;
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*o.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*o.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            printf!(b"%d ", x);
        }
    }
    {
        temporary!(__tmp_168: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            (({
                temporary!(
                    __tmp_168,
                    CxxVector::construct(
                        (__tmp_168.as_pointer()),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([2, 3,])))).decay()),
                            2
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                );
                std_ranges___includes_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(includes_81.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , RvalueRef ::bind ( __tmp_168.as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , )
            }) as i32)
        )
    };
    let __decomp_112 : Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new({ temporary!(__tmp_169: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_169 = Rc::new(RefCell::new(3 ))); std_ranges___equal_range_fn :: operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(equal_range_79.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( __tmp_169.as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , ) } ) } )) ;
    object!(l, (RandomAccessIterator<i32>), |l| ({
        get_49(l.clone(), RvalueRef::bind(__decomp_112.as_pointer()))
    }));
    object!(h, (RandomAccessIterator<i32>), |h| ({
        get_50(h.clone(), RvalueRef::bind(__decomp_112.as_pointer()))
    }));
    printf!(
        b"%d ",
        (({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                (h.as_pointer()).bind_lvalue_const(),
                (l.as_pointer()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }) as i32)
    );
    {
        temporary!(__tmp_172: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_171: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_174: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            ((match (
                temporary!(
                    __tmp_171,
                    ({
                        temporary!(__tmp_172 = Rc::new(RefCell::new(3)));
                        std_ranges___upper_bound_fn :: operator_call_2_class_std_vector_int__ref_int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(upper_bound_78.with(|v| v.as_pointer()) ) , __tmp_171.as_pointer() , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( __tmp_172.as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , )
                    })
                ),
                temporary!(__tmp_174 = Rc::new(RefCell::new((*a.borrow()).begin()))),
            ) {
                (__tmp_170, __tmp_173) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_170).clone()).bind_lvalue_const(),
                            ((__tmp_173).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32)
        )
    };
    let s : Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new({ temporary!(__tmp_175: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_175, CxxVector::construct((__tmp_175.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new(((Rc::new(RefCell::new(Box::<[_]>::from( [ 3 , 4 , ] ) ))).decay() ), 2) ))).as_pointer()).bind_parameter_object(),)) ); std_ranges___search_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(search_53.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , RvalueRef ::bind ( __tmp_175.as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) } ) } )) ;
    {
        temporary!(__tmp_177: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_179: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            ((match (
                temporary!(
                    __tmp_177,
                    ({
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(s .as_pointer() ) , __tmp_177.as_pointer() , )
                    })
                ),
                temporary!(__tmp_179 = Rc::new(RefCell::new((*a.borrow()).begin()))),
            ) {
                (__tmp_176, __tmp_178) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_176).clone()).bind_lvalue_const(),
                            ((__tmp_178).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32)
        )
    };
    let m : Value<std_ranges_in_in_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { std_ranges___mismatch_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(mismatch_52.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( b .as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) } ) )) ;
    printf!(
        b"%d ",
        ((Indirection::indirection((field_ptr!(m.as_pointer(), in1)).bind_lvalue_const()))
            .as_pointer()
            .read())
    );
    {
        temporary!(__tmp_180: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_181: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_180 = Rc::new(RefCell::new(2)));
                temporary!(__tmp_181 = Rc::new(RefCell::new(9)));
                std_ranges___replace_fn :: operator_call_2_class_std_vector_int__ref_int_int_struct_std_identity ( LvalueRef::bind(replace_59.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( a .as_pointer() ) , LvalueRef ::bind ( __tmp_180.as_pointer() ) , LvalueRef ::bind ( __tmp_181.as_pointer() ) , <std_identity >::default() , )
            });
        }
    };
    {
        temporary!(__tmp_182: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_182 = Rc::new(RefCell::new(8)));
                std_ranges___replace_if_fn :: operator_call_2_class_std_vector_int__ref_int_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_44_20_ ( LvalueRef::bind(replace_if_60.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( a .as_pointer() ) , FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { { return ( x == 1 ) ;
} } ) , LvalueRef ::bind ( __tmp_182.as_pointer() ) , <std_identity >::default() , )
            });
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*a.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*a.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            printf!(b"%d ", x);
        }
    }
    {
        let __v: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___generate_fn :: operator_call_2_class_std_vector_int__ref_class__lambda_at_ranges_algorithms_cpp_47_18_ ( LvalueRef::bind(generate_61.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( b .as_pointer() ) , { lambda! ( { let n : Value<i32 > = Rc::new(RefCell::new(0 )) ;
} , | | -> i32 { return (*n.borrow_mut()) . postfix_inc () ;
} )  } , ) ;
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*b.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*b.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            printf!(b"%d ", x);
        }
    }
    printf!(
        b"%d ",
        (({
            std_ranges___lexicographical_compare_fn :: operator_call_2_class_std_vector_int__ref_class_std_vector_int__ref_struct_std_identity_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(lexicographical_compare_89.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( b .as_pointer() ) , LvalueRef ::bind ( a .as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , <std_identity >::default() , )
        }) as i32)
    );
    {
        temporary!(__tmp_183: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d " , ((Indirection::indirection((temporary!(__tmp_183, std_ranges___adjacent_find_fn :: operator_call_2_class_std_vector_int__ref_struct_std_identity_struct_std_ranges_equal_to ( LvalueRef::bind(adjacent_find_54.with(|v| v.as_pointer()) ) , __tmp_183.as_pointer() , LvalueRef ::bind ( o .as_pointer() ) , <std_ranges_equal_to >::default() , <std_identity >::default() , ) )).bind_lvalue_const())).as_pointer() .read()) )
    };
    {
        let __v: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___make_heap_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(make_heap_68.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( a .as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , ) ;
    };
    {
        let __v: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___pop_heap_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(pop_heap_66.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( a .as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , ) ;
    };
    {
        temporary!(__tmp_184: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_186: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_185: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_184 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_185, {
                    let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                    Subtraction::subtraction(
                        (__tmp_185.as_pointer()),
                        (temporary!(__tmp_186 = Rc::new(RefCell::new((*a.borrow()).end()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                std_ranges___sort_heap_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(sort_heap_70.with(|v| v.as_pointer()) ) , __v.as_pointer() , ParameterObject::bind(__tmp_184.as_pointer()) , ParameterObject::bind(__tmp_185.as_pointer()) , <std_ranges_less >::default() , <std_identity >::default() , )
            });
        }
    };
    {
        temporary!(__tmp_188: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_187: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_187, {
                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                    Addition::addition(
                        (__tmp_187.as_pointer()),
                        (temporary!(__tmp_188 = Rc::new(RefCell::new((*a.borrow()).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                std_ranges___nth_element_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(nth_element_76.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( a .as_pointer() ) , ParameterObject::bind(__tmp_187.as_pointer()) , <std_ranges_less >::default() , <std_identity >::default() , )
            });
        }
    };
    printf!(b"%d ", (({ (*a.borrow()).element((2_usize)) }).read()));
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            ( { std_ranges___next_permutation_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(next_permutation_90.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( b .as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , ) } ) . found
        })
    {
        __do_while = false;
    }
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*b.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*b.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            printf!(b"%d ", x);
        }
    }
    {
        temporary!(__tmp_190: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_189: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_189, {
                    let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                    Addition::addition(
                        (__tmp_189.as_pointer()),
                        (temporary!(__tmp_190 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                std_ranges___partial_sort_fn :: operator_call_2_class_std_vector_int__ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(partial_sort_74.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , ParameterObject::bind(__tmp_189.as_pointer()) , <std_ranges_less >::default() , <std_identity >::default() , )
            });
        }
    };
    {
        temporary!(__tmp_191: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_192: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_193: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d %d %d\n" , (({ ((*v.borrow()) ).element((0_usize )) }) .read()) , (({ ((*v.borrow()) ).element((1_usize )) }) .read()) , ((( { temporary!(__tmp_191 = Rc::new(RefCell::new(7 ))); temporary!(__tmp_192 = Rc::new(RefCell::new(1 ))); temporary!(__tmp_193 = Rc::new(RefCell::new(5 ))); std_ranges___clamp_fn :: operator_call_1_int_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(clamp_85.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( __tmp_191.as_pointer() ) , LvalueRef ::bind ( __tmp_192.as_pointer() ) , LvalueRef ::bind ( __tmp_193.as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , ) } ) ).const_cast().read()) )
    };
}
pub fn test_b_5_113() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 1, 4, 2,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(w, (CxxVector<Vec<i8>>), |w| {
        temporary!(__tmp_194: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (w.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_194 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"pear")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"fig")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"apple")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        let __v: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_class__lambda_at_ranges_algorithms_cpp_71_18_ ( LvalueRef::bind(sort_73.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( w .as_pointer() ) , <std_ranges_less >::default() , { FnPtr::<fn(LvalueRef<Const<Vec<i8> >>,) -> usize >::new ( | s: LvalueRef<Const<Vec<i8> >>, | -> usize { { let s = s.const_cast(); return (((*s.upgrade().deref()) ).len() - 1) ;
} } )  } , ) ;
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*w.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*w.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(b"%s ", (x.decay()));
        }
    }
    {
        let __v: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_ranges_less_struct_std_identity ( LvalueRef::bind(sort_73.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( w .as_pointer() ) , <std_ranges_less >::default() , <std_identity >::default() , ) ;
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*w.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*w.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(b"%s ", (x.decay()));
        }
    }
    object!(f, (RandomAccessIterator<Vec<i8>>), |f| {
        std_ranges___find_if_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_struct_std_identity_class__lambda_at_ranges_algorithms_cpp_78_21_ ( LvalueRef::bind(find_if_51.with(|v| v.as_pointer()) ) , f.clone() , LvalueRef ::bind ( w .as_pointer() ) , FnPtr::<fn(LvalueRef<Const<Vec<i8> >>,) -> bool >::new ( | x: LvalueRef<Const<Vec<i8> >>, | -> bool { { let x = x.const_cast(); return ( { basic_string_starts_with_115 ( LvalueRef ::bind ( (x ).clone() ) , Ptr::<i8 >::from_string_literal(b"f" ) , ) } ) ;
} } ) , <std_identity >::default() , )
    });
    printf!(
        b"%s ",
        (Indirection::indirection((f.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .decay())
    );
    {
        temporary!(__tmp_197: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_196: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_algorithms_cpp_80_30__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_195: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_80_30__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_195,
                ({
                    temporary!(
                        __tmp_196 = Rc::new(RefCell::new(
                            ({
                                temporary!(
                                    __tmp_197 = Rc::new(RefCell::new(lambda!(
                                        Generic,
                                        {},
                                        |x: LvalueRef<Vec<i8>>| -> bool {
                                            let x = x.as_pointer();
                                            return (((*x.upgrade().deref()).len() - 1) > 3_usize);
                                        }
                                    )))
                                );
                                std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_algorithms_cpp_80_30_ ( LvalueRef::bind(field_ptr!(filter_101.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_197.as_pointer() ) , )
                            })
                        ))
                    );
                    operator_bitor_96(
                        __tmp_195.as_pointer(),
                        LvalueRef::bind(w.as_pointer()),
                        RvalueRef::bind(__tmp_196.as_pointer()),
                    )
                })
            );
            std_ranges___for_each_fn :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char_______class__lambda_at_ranges_algorithms_cpp_80_30___struct_std_identity_class__lambda_at_ranges_algorithms_cpp_81_15_ ( LvalueRef::bind(for_each_58.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_195.as_pointer() ) , FnPtr::<fn(LvalueRef<Vec<i8> >,)>::new ( | x: LvalueRef<Vec<i8> >, | { { let x = x.as_pointer(); {let __s = (Ptr::<i8 >::from_string_literal(b"!" ) ).to_c_bytes(); x.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));} ;
} } ) , <std_identity >::default() , )
        })
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*w.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*w.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(b"%s ", (x.decay()));
        }
    }
    let len : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__ > = Rc::new(RefCell::new({ temporary!(__tmp_199: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_198: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_algorithms_cpp_84_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_198 = Rc::new(RefCell::new(( { temporary!(__tmp_199 = Rc::new(RefCell::new(FnPtr::<fn(LvalueRef<Const<Vec<i8> >>,) -> usize >::new ( | s: LvalueRef<Const<Vec<i8> >>, | -> usize { { let s = s.const_cast(); return (((*s.upgrade().deref()) ).len() - 1) ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_algorithms_cpp_84_32_ ( LvalueRef::bind(field_ptr!(transform_108.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_199.as_pointer() ) , ) } ) ))); operator_bitor_97 ( LvalueRef ::bind ( w .as_pointer() ) , RvalueRef ::bind ( __tmp_198.as_pointer() ) , ) } ) } )) ;
    printf!(
        b"%d ",
        (({
            accumulate_116(
                ({
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__::begin_5 ( LvalueRef::bind(len .as_pointer() ) , )
                }),
                ({
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_ranges_algorithms_cpp_84_32__::end_8 ( LvalueRef::bind(len .as_pointer() ) , )
                }),
                0,
            )
        }) as i32)
    );
    let j: Value<std_ranges_iota_view_char__char_> = Rc::new(RefCell::new({
        temporary!(__tmp_200: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_201: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_200 = Rc::new(RefCell::new(('a' as i8))));
            temporary!(__tmp_201 = Rc::new(RefCell::new(('e' as i8))));
            std_ranges_views__Iota::operator_call_2_char_char(
                LvalueRef::bind(iota_93.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_200.as_pointer()),
                RvalueRef::bind(__tmp_201.as_pointer()),
            )
        })
    }));
    {
        let __begin1: Value<std_ranges_iota_view_char__char___Iterator> = Rc::new(RefCell::new(
            ({ std_ranges_iota_view_char__char_::begin(LvalueRef::bind(j.as_pointer())) }),
        ));
        let __end1: Value<std_ranges_iota_view_char__char___Iterator> = Rc::new(RefCell::new(
            ({ std_ranges_iota_view_char__char_::end_9(LvalueRef::bind(j.as_pointer())) }),
        ));
        'loop_: while !({
            operator_eq_91(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_ranges_iota_view_char__char___Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                });
                {
                    let mut __tmp_202 = { (c as i32) };
                    match libcc2rs::c_stdout().write_stream(&[(__tmp_202) as u8]) {
                        1 => (__tmp_202) as u8 as i32,
                        _ => -1,
                    }
                };
            }
            std_ranges_iota_view_char__char___Iterator::operator_inc_5(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    const _: () = assert!(true, "r::range<decltype(j)>");;
    {
        temporary!(__tmp_203: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %d\n",
            ({
                std_ranges___access__Size::operator_call_2_class_std_vector_int__ref(
                    LvalueRef::bind(size_7.with(|v| v.as_pointer())),
                    LvalueRef::bind(v.as_pointer()),
                )
            }),
            ((Indirection::indirection(
                (temporary!(
                    __tmp_203,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
                        __tmp_203.as_pointer(),
                        LvalueRef::bind(v.as_pointer()),
                    )
                ))
                .bind_lvalue_const()
            ))
            .as_pointer()
            .read())
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct It_114 {
    #[offset(0)]
    pub n: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_b_4_111() });
    ({ test_b_5_113() });
    return 0;
}
pub fn push_heap_63(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    let mut child: isize = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } - 1_isize);
    'loop_: while (child > 0_isize) {
        let mut parent: isize = ((child - 1_isize) / 2_isize);
        if !({
            (*comp.borrow())
                .spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                .call(
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new((parent)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new((child)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                )
        }) {
            return;
        }
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((parent)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((child)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub fn sift_down_117(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    'loop_: while true {
        let mut child: i64 = ((2_i64 * parent) + 1_i64);
        if (child >= n) {
            return;
        }
        if ((child + 1_i64) < n)
            && ({
                (*comp.borrow())
                    .spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                    .call(
                        LvalueRef::bind({
                            let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                            Subscripting::subscripting(
                                ((first).clone()).bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                            .as_pointer()
                        }),
                        LvalueRef::bind({
                            let __n: Value<isize> =
                                Rc::new(RefCell::new(((child + 1_i64) as isize)));
                            Subscripting::subscripting(
                                ((first).clone()).bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                            .as_pointer()
                        }),
                    )
            })
        {
            child.prefix_inc();
        }
        if !({
            (*comp.borrow())
                .spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                .call(
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                )
        }) {
            return;
        }
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub fn pop_heap_65(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    let mut n: isize = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } - 1_isize);
    if (n > 0_isize) {
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((0_isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((n)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_204: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_204,
                    Constructor::construct(
                        (__tmp_204.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                sift_down_117(
                    ParameterObject::bind(__tmp_204.as_pointer()),
                    ((n - n) as i64),
                    (n as i64),
                    { (*comp.borrow()).copy_from() },
                )
            })
        };
    }
}
pub fn make_heap_67(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = (n / 2_isize);
        'loop_: while (i > 0_isize) {
            i.prefix_dec();
            {
                temporary!(__tmp_205: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_205,
                        Constructor::construct(
                            (__tmp_205.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    sift_down_117(
                        ParameterObject::bind(__tmp_205.as_pointer()),
                        (i as i64),
                        (n as i64),
                        { (*comp.borrow()).copy_from() },
                    )
                })
            };
        }
    }
}
pub fn sort_heap_69(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    'loop_: while ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_206: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_207: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_206,
                        Constructor::construct(
                            (__tmp_206.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_207,
                        Constructor::construct(
                            (__tmp_207.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_65(
                        ParameterObject::bind(__tmp_206.as_pointer()),
                        ParameterObject::bind(__tmp_207.as_pointer()),
                        { (*comp.borrow()).copy_from() },
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_71(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_208: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_209: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_208,
                Constructor::construct(
                    (__tmp_208.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_209,
                Constructor::construct(
                    (__tmp_209.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_118(
                ParameterObject::bind(__tmp_208.as_pointer()),
                ParameterObject::bind(__tmp_209.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        })
    };
}
pub fn sort_72(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_210: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_211: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_210,
                Constructor::construct(
                    (__tmp_210.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_211,
                Constructor::construct(
                    (__tmp_211.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_119(
                ParameterObject::bind(__tmp_210.as_pointer()),
                ParameterObject::bind(__tmp_211.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        })
    };
}
pub fn stable_sort_generic_118(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_212: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_213: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_212, Constructor::construct((__tmp_212.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_213, Constructor::construct((__tmp_213.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<Generic> > = comp .as_pointer() ;
} , | a: LvalueRef<Const<Vec<i8> >>, b: LvalueRef<Const<Vec<i8> >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return ( { (*comp.upgrade().deref()) .spec::<fn(LvalueRef<Const<Vec<i8> >>,LvalueRef<Const<Vec<i8> >>,) -> bool >(3) .call ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_119(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_214: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_215: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_214, Constructor::construct((__tmp_214.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_215, Constructor::construct((__tmp_215.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<Generic> > = comp .as_pointer() ;
} , | a: LvalueRef<Const<Vec<i8> >>, b: LvalueRef<Const<Vec<i8> >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return ( { (*comp.upgrade().deref()) .spec::<fn(LvalueRef<Const<Vec<i8> >>,LvalueRef<Const<Vec<i8> >>,) -> bool >(6) .call ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_120(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_216: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_217: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_216,
                Constructor::construct(
                    (__tmp_216.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_217,
                Constructor::construct(
                    (__tmp_217.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<Generic>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return ({
                        (*comp.upgrade().deref())
                            .spec::<fn(LvalueRef<Const<i32>>, LvalueRef<Const<i32>>) -> bool>(7)
                            .call(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
                    });
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn nth_element_75(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let nth = nth.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_218: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_219: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_218,
                Constructor::construct(
                    (__tmp_218.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_219,
                Constructor::construct(
                    (__tmp_219.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_120(
                ParameterObject::bind(__tmp_218.as_pointer()),
                ParameterObject::bind(__tmp_219.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        })
    };
}
pub fn accumulate_116(
    first : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_,
    last : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_,
    mut init: i32,
) -> i32 {
    let first : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ >  = Rc::new(RefCell::new(last)) ;
    'loop_: while !({
        operator_eq_102(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            init = ( ( ( ( ( init ) as u64 ) ) . wrapping_add ( ( { std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ) ) as i32 ) ;
        }
        std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_ranges_algorithms_cpp_84_32____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    return init;
}
pub fn ref_98(object: LvalueRef<FnPtr<Generic>>) -> Ptr<FnPtr<Generic>> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn reference_wrapper_operator_Call_31(
    wrapper: LvalueRef<Const<Ptr<FnPtr<Generic>>>>,
    args: LvalueRef<Vec<i8>>,
) -> bool {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_32(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn __normal_iterator_operator_Spaceship_104(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((a).clone()).bind_lvalue_const(),
                ((b).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }),
        &(0_isize),
    ));
}
pub fn basic_string_starts_with_115(self_: LvalueRef<Const<Vec<i8>>>, mut chars: Ptr<i8>) -> bool {
    let self_ = self_.const_cast();
    let mut i: usize = 0_usize;
    'loop_: while (((elem!(chars, i).read()) as i32) != (0_i8 as i32)) {
        if ({ i } == { ((*self_.upgrade().deref()).len() - 1) })
            || ({ ((index!(self_, i).read()) as i32) } != { ((elem!(chars, i).read()) as i32) })
        {
            return false;
        }
        i.prefix_inc();
    }
    return true;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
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
pub struct std_ranges_views__Elements_0_;
pub fn __cpp2rust_init_globals() {
    let _ = swap_0.with(|_| ());
    let _ = iter_swap_1.with(|_| ());
    let _ = disable_sized_range_3.with(|_| ());
    let _ = enable_borrowed_range_4.with(|_| ());
    let _ = begin_5.with(|_| ());
    let _ = end_6.with(|_| ());
    let _ = size_7.with(|_| ());
    let _ = empty_8.with(|_| ());
    let _ = data_9.with(|_| ());
    let _ = enable_view_10.with(|_| ());
    let _ = enable_view_11.with(|_| ());
    let _ = advance_12.with(|_| ());
    let _ = distance_13.with(|_| ());
    let _ = next_14.with(|_| ());
    let _ = prev_15.with(|_| ());
    let _ = __is_normal_iterator_41.with(|_| ());
    let _ = __is_normal_iterator_42.with(|_| ());
    let _ = __is_reverse_iterator_43.with(|_| ());
    let _ = __is_reverse_iterator_44.with(|_| ());
    let _ = __is_move_iterator_45.with(|_| ());
    let _ = copy_47.with(|_| ());
    let _ = _S_store_size_48.with(|_| ());
    let _ = find_if_51.with(|_| ());
    let _ = mismatch_52.with(|_| ());
    let _ = search_53.with(|_| ());
    let _ = adjacent_find_54.with(|_| ());
    let _ = for_each_58.with(|_| ());
    let _ = replace_59.with(|_| ());
    let _ = replace_if_60.with(|_| ());
    let _ = generate_61.with(|_| ());
    let _ = reverse_62.with(|_| ());
    let _ = push_heap_64.with(|_| ());
    let _ = pop_heap_66.with(|_| ());
    let _ = make_heap_68.with(|_| ());
    let _ = sort_heap_70.with(|_| ());
    let _ = sort_73.with(|_| ());
    let _ = partial_sort_74.with(|_| ());
    let _ = nth_element_76.with(|_| ());
    let _ = lower_bound_77.with(|_| ());
    let _ = upper_bound_78.with(|_| ());
    let _ = equal_range_79.with(|_| ());
    let _ = merge_80.with(|_| ());
    let _ = includes_81.with(|_| ());
    let _ = set_union_82.with(|_| ());
    let _ = set_intersection_83.with(|_| ());
    let _ = set_difference_84.with(|_| ());
    let _ = clamp_85.with(|_| ());
    let _ = __ptr_to_nonvolatile_86.with(|_| ());
    let _ = lexicographical_compare_89.with(|_| ());
    let _ = next_permutation_90.with(|_| ());
    let _ = iota_93.with(|_| ());
    let _ = _S_arity_99.with(|_| ());
    let _ = _S_has_simple_extra_args_100.with(|_| ());
    let _ = filter_101.with(|_| ());
    let _ = _S_arity_106.with(|_| ());
    let _ = _S_has_simple_extra_args_107.with(|_| ());
    let _ = transform_108.with(|_| ());
    let _ = elements_109.with(|_| ());
    let _ = elements_110.with(|_| ());
}
