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
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_unsigned_long_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<u64>,
    ) -> LvalueRef<u64> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_less {}
impl std_ranges_less {
    pub fn operator_call_1_unsigned_long_ref_unsigned_long_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<u64>,
        u_: LvalueRef<u64>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return { t_.read() } < { u_.read() };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
thread_local!(
    pub static default_sentinel_0: Value<std_default_sentinel_t> =
        Rc::new(RefCell::new(<std_default_sentinel_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_wchar_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_wchar_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_wchar_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_wchar_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char16_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char16_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char16_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char16_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char32_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char32_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char32_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char32_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char8_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char8_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char8_t_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char8_t_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_char_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_char_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std__Bit_iterator_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std__Bit_iterator_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std__Bit_const_iterator_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std__Bit_const_iterator_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_unsigned_long_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_unsigned_long_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected_const_unsigned_long_ptr__std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected_const_unsigned_long_ptr__std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_int_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_int_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char______Iterator_true__ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char______Iterator_true__ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_int_ptrref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_int_ptrconst_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove {}
impl std_ranges___imove__IterMove {
    fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_char_ptr__class_std_vector_char____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        e_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) -> RvalueRef<i32> {
        let this = this.const_cast();
        let e_ = e_.const_cast();
        {
            {
                return RvalueRef::bind(
                    (Indirection::indirection(((e_).clone()).bind_lvalue_const())).as_pointer(),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class___gnu_cxx___normal_iterator_char_ptr__class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        e_: LvalueRef<Const<RandomAccessIterator<i8>>>,
    ) -> RvalueRef<i8> {
        let this = this.const_cast();
        let e_ = e_.const_cast();
        {
            {
                return RvalueRef::bind(
                    (Indirection::indirection(((e_).clone()).bind_lvalue_const())).as_pointer(),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static iter_move_1: Value<std_ranges___imove__IterMove> =
        Rc::new(RefCell::new(<std_ranges___imove__IterMove>::default()));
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_index_2: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_integer_sequence_unsigned_long__0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ {
    fn __concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_pointer();
        Constructor::construct(field_ptr!(this, base_), (((base).clone()).bind_rvalue(),));
    }
    pub fn base_6(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, base_));
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<i32> {
        let this = this.const_cast();
        return RvalueRef ::bind ( (  { std_ranges___imove__IterMove :: operator_call_2_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(iter_move_1.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , base_) ) , ) }   ).as_pointer() ) ;
    }    pub fn operator_inc_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = RandomAccessIterator<i32>;
    type Reference = RvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return Cpp17EqualityComparable::is_equal(((  { std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ).bind_lvalue_const(), ((  { std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast() ).bind_lvalue_const()) ;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_piecewise_construct_t {}
pub fn __invoke_4(
    __return: Ptr<RandomAccessIterator<i32>>,
    f: LvalueRef<Const<std_ranges___access__Begin>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
) {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind((f ).clone()) , __return.clone() , LvalueRef ::bind ( (args ).clone() ) , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    __return: Ptr<RandomAccessIterator<i8>>,
    f: LvalueRef<Const<std_ranges___access__Begin>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
) {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind((f ).clone()) , __return.clone() , LvalueRef ::bind ( (args ).clone() ) , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}pub fn __invoke_6 ( f: RvalueRef<FnPtr<Generic> >, args_1: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___ >>, args_2: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___ >>, ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ ( *f.upgrade().deref()  ).clone() }) .spec::<fn(LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___ >>,LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___ >>,) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >(0) .call ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i8>>>) -> LvalueRef<i8>>(1)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> std_tuple_int_ref__char_ref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(
    f: LvalueRef<Const<std_ranges___access__Size>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
) -> u64 {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return ({
            std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args ).clone() ) , )
        }) as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(
    f: LvalueRef<Const<std_ranges___access__Size>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
) -> u64 {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return ({
            std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args ).clone() ) , )
        }) as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_12(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    args_2: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
                    LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
                ) -> std_tuple_unsigned_long__unsigned_long_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_13(f: LvalueRef<std_identity>, args: LvalueRef<u64>) -> LvalueRef<u64> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_unsigned_long_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_14(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<u64>,
    args_2: LvalueRef<u64>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_less::operator_call_1_unsigned_long_ref_unsigned_long_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: RvalueRef<u64>,
    args_2: RvalueRef<u64>,
) -> u64 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(u64, u64) -> u64>(0)
                .call(args_1.read(), args_2.read())
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_16(f: LvalueRef<FnPtr<Generic>>, args: LvalueRef<RandomAccessIterator<i8>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<RandomAccessIterator<i8>>)>(0)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_17(f: LvalueRef<FnPtr<Generic>>, args: LvalueRef<RandomAccessIterator<i32>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<RandomAccessIterator<i32>>)>(1)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_18(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<RandomAccessIterator<i32>>,
    args_2: LvalueRef<RandomAccessIterator<i8>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            ({ ( *f.upgrade().deref()  ).clone() }) .spec::<fn(LvalueRef<RandomAccessIterator<i32> >,LvalueRef<RandomAccessIterator<i8> >,)>(0) .call ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        };
        return;
    }
}
pub fn __invoke_19(f: LvalueRef<FnPtr<Generic>>, args: LvalueRef<RandomAccessIterator<i8>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<RandomAccessIterator<i8>>)>(0)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_20(f: LvalueRef<FnPtr<Generic>>, args: LvalueRef<RandomAccessIterator<i32>>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<RandomAccessIterator<i32>>)>(1)
                .call(LvalueRef::bind((args).clone()))
        };
        return;
    }
}
pub fn __invoke_21(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<RandomAccessIterator<i32>>,
    args_2: LvalueRef<RandomAccessIterator<i8>>,
) {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            ({ ( *f.upgrade().deref()  ).clone() }) .spec::<fn(LvalueRef<RandomAccessIterator<i32> >,LvalueRef<RandomAccessIterator<i8> >,)>(0) .call ( LvalueRef ::bind ( (args_1 ).clone() ) , LvalueRef ::bind ( (args_2 ).clone() ) , )
        };
        return;
    }
}
pub fn __invoke_22(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_23(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                ) -> std_tuple_int_ref__int_ref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_24(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_25(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i8>>>) -> LvalueRef<i8>>(1)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_26(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> std_tuple_int_ref__char_ref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_27(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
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
pub fn __invoke_28(
    f: LvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_29(
    f: LvalueRef<Const<std_ranges___imove__IterMove>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> RvalueRef<i32> {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return RvalueRef ::bind ( (  { std_ranges___imove__IterMove :: operator_call_2_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_30(
    f: LvalueRef<Const<std_ranges___imove__IterMove>>,
    args: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> RvalueRef<i8> {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return RvalueRef ::bind ( (  { std_ranges___imove__IterMove :: operator_call_2_const_class___gnu_cxx___normal_iterator_char_ptr__class_std_vector_char____ref ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_31(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> std_tuple_int_refref__char_refref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> std_tuple_int_refref__char_refref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_32(
    f: LvalueRef<FnPtr<fn(i32, i8) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i8>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args_1.read(), args_2.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_33(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> i32>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_34(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args_1.read(), args_2.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_35(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                ) -> i32>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_36(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_37(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i8>>>) -> LvalueRef<i8>>(1)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_38(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> std_tuple_int_ref__char_ref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_39(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_40(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i8>>>) -> LvalueRef<i8>>(1)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_41(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> std_tuple_int_ref__char_ref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_42(
    f: LvalueRef<Const<FnPtr<fn(i32, i8) -> i32>>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i8>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args_1.read(), args_2.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_43(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i8>>>,
                ) -> i32>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_44(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return LvalueRef::bind(
            ({
                ({ (*f.upgrade().deref()).clone() })
                    .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                    .call(LvalueRef::bind((args).clone()))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_45(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                ) -> std_tuple_int_ref__int_ref_>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
                )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_46(
    f: LvalueRef<Const<FnPtr<fn(i32, i32) -> i32>>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args_1.read(), args_2.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_47(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                    LvalueRef<Const<RandomAccessIterator<i32>>>,
                ) -> i32>(0)
                .call(
                    LvalueRef::bind((args_1).clone()),
                    LvalueRef::bind((args_2).clone()),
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
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___ >, rest: RvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___ >, ) { let first = first.as_pointer(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
field!(this, element).write(( *first.upgrade().deref()  ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ , #[offset(8)] #[byte_size(8)] pub element : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { }
impl std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: std_ranges_ref_view_std_vector_char__std_allocator_char___,
}
impl std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<RandomAccessIterator<i32> >, rest: RvalueRef<RandomAccessIterator<i8> >, ) { let first = first.as_pointer(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
Constructor::construct( field_ptr!(this, element) , (((first ).clone()).bind_rvalue(),)) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , #[offset(8)] #[byte_size(8)] pub element : RandomAccessIterator<i32> , }
impl std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1(field_ptr!(this, __base)) ;
field!(this, element).write(RandomAccessIterator::default() ); } }
impl std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<RandomAccessIterator<i8> >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); Constructor::construct( field_ptr!(this, element) , (((first ).clone()).bind_rvalue(),)) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: RandomAccessIterator<i8>,
}
impl std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); field!(this, element).write(RandomAccessIterator::default() ); } }
impl std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__char_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__char_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {}
impl std___cpp2rust_tuple_elements_1__char_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__char_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl std___cpp2rust_tuple_elements_1__char_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__char_,
    #[offset(4)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__char_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i8,
}
impl std___cpp2rust_tuple_elements_1__char_ {}
impl std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<u64>,
        rest: RvalueRef<u64>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__unsigned_long_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__unsigned_long_,
    #[offset(8)]
    pub element: u64,
}
impl std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {}
impl std___cpp2rust_tuple_elements_1__unsigned_long_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u64>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__unsigned_long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: u64,
}
impl std___cpp2rust_tuple_elements_1__unsigned_long_ {}
impl std___cpp2rust_tuple_elements_0__long__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i64>>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.const_cast();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__long__int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    #[offset(8)]
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_0__long__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i8>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i8>,
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__long__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    pub element: i64,
}
impl std___cpp2rust_tuple_elements_0__long__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
thread_local!(
    pub static value_48: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____
{}
pub fn __cpp2rust_element_49(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_50(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_51(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_>,
) -> LvalueRef<u64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_52(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__unsigned_long_>,
) -> LvalueRef<u64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_53(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__char_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_54(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_ref_>,
) -> LvalueRef<i8> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_55(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__long__int_ref_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_56(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_57(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((field!(elements, element).cloned()).clone());
}
pub fn __cpp2rust_element_58(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_59(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_60(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_61(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
thread_local!(
    pub static __cpp2rust_tuple_dangles_62: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_tuple_dangles_63: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_tuple_dangles_64: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_tuple_dangles_65: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_tuple_dangles_66: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_tuple_dangles_67: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_tuple_dangles_68: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static __cpp2rust_is_tuple_69: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_70: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_71: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_72: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_73: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_74: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_is_tuple_75: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_76: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_77: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_78: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_tuple_79: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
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
impl std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub  fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___ >, values_1: RvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___ >, ) { let values_0 = values_0.as_pointer(); let values_1 = values_1.as_pointer(); std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char____unusable
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(16)] pub __elements : std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn construct_1(this: Ptr<Self>, ) { std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1(field_ptr!(this, __elements)) ;
} }
impl std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub  fn constructor_3_2(this: Ptr<Self>, values_0: RvalueRef<RandomAccessIterator<i32> >, values_1: RvalueRef<RandomAccessIterator<i8> >, ) { let values_0 = values_0.as_pointer(); let values_1 = values_1.as_pointer(); std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int______gnu_cxx___normal_iterator_char_ptr__std_vector_char____unusable
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(16)] pub __elements : std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__char__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__char_,
}
impl std_tuple_int_ref__char_ref_ {
    pub fn constructor_2_1(this: Ptr<Self>, values_0: LvalueRef<i32>, values_1: LvalueRef<i8>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__char_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_ref__char_ref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_tuple_int_ref__char_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__char_ref_,
}
impl std_tuple_unsigned_long__unsigned_long_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<u64>, values_1: RvalueRef<u64>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_unsigned_long__unsigned_long__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_unsigned_long__unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_long__int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_long__int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__long__int_,
}
impl std_tuple_long__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<i64>>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__long__int_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_long__int_ref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_long__int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__long__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub fn constructor_2_1(this: Ptr<Self>, values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_ref__int_ref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_tuple_int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i8>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int_refref__char_refref__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int_refref__char_refref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_int_refref__char_refref_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
pub fn get_80(
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_49(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_81(
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_50(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_82(
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_58(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_83(
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_59(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_84(
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_60(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_85(
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i8>>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_61(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_86(t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>) -> RvalueRef<u64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_51(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_87(t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>) -> RvalueRef<u64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_52(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_88(t: RvalueRef<std_tuple_int_ref__char_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_53(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_89(t: RvalueRef<std_tuple_int_ref__char_ref_>) -> LvalueRef<i8> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_54(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_90(t: RvalueRef<std_tuple_long__int_ref_>) -> RvalueRef<i64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_55(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_91(t: RvalueRef<std_tuple_long__int_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_56(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_92(t: RvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_57(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_93(t: RvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_56(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}pub fn __cpp2rust_apply_94 ( f: RvalueRef<FnPtr<Generic> >, t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, mut _a2 : std___cpp2rust_indices_0__1_ , ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_6(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_82(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_83(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_95(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_9(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_96(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_12(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_82(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_83(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_97(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> u64 {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return {
        __invoke_15(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind(({ get_86(RvalueRef::bind((t).clone())) }).as_pointer()),
            RvalueRef::bind(({ get_87(RvalueRef::bind((t).clone())) }).as_pointer()),
        )
    };
}
pub fn __cpp2rust_apply_98(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
    mut _a2: std___cpp2rust_indices_0__1_,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_18(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_80(LvalueRef::bind((t).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_81(LvalueRef::bind((t).clone())) }).as_pointer()),
        )
    };
    return;
}
pub fn __cpp2rust_apply_99(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
    mut _a2: std___cpp2rust_indices_0__1_,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_21(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_80(LvalueRef::bind((t).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_81(LvalueRef::bind((t).clone())) }).as_pointer()),
        )
    };
    return;
}
pub fn __cpp2rust_apply_100(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__int_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_23(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(t.decay()),
            LvalueRef::bind(t.decay().offset((1) as isize)),
        )
    };
}
pub fn __cpp2rust_apply_101(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_26(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_102(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_refref__char_refref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_31(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_103(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_33(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_104(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_35(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(t.decay()),
            LvalueRef::bind(t.decay().offset((1) as isize)),
        )
    };
}
pub fn __cpp2rust_apply_105(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_38(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_106(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_41(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_107(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_43(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_84(LvalueRef::bind((t).clone())) }).const_cast()),
            LvalueRef::bind(({ get_85(LvalueRef::bind((t).clone())) }).const_cast()),
        )
    };
}
pub fn __cpp2rust_apply_108(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__int_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_45(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(t.decay()),
            LvalueRef::bind(t.decay().offset((1) as isize)),
        )
    };
}
pub fn __cpp2rust_apply_109(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __invoke_47(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(t.decay()),
            LvalueRef::bind(t.decay().offset((1) as isize)),
        )
    };
}pub fn apply_110 ( f: RvalueRef<FnPtr<Generic> >, t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_94(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_111(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_95(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_112(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_96(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_113(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>,
) -> u64 {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return {
        __cpp2rust_apply_97(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_114(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_98(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
    return;
}
pub fn apply_115(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_99(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
    return;
}
pub fn apply_116(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_100(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_117(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_101(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_118(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_refref__char_refref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_102(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_119(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_103(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_120(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_104(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_121(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_105(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_122(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_106(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_123(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_107(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_124(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_108(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn apply_125(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> i32 {
    let f = f.as_pointer();
    let t = t.const_cast();
    return {
        __cpp2rust_apply_109(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    };
}
pub fn __cpp2rust_tuple_equal_126(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return (Cpp17EqualityComparable::is_equal(
            (({ get_84(LvalueRef::bind((a).clone())) }).const_cast()).bind_lvalue_const(),
            (({ get_84(LvalueRef::bind((b).clone())) }).const_cast()).bind_lvalue_const(),
        )) && ({
            __cpp2rust_tuple_equal_127(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_127(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return (Cpp17EqualityComparable::is_equal(
            (({ get_85(LvalueRef::bind((a).clone())) }).const_cast()).bind_lvalue_const(),
            (({ get_85(LvalueRef::bind((b).clone())) }).const_cast()).bind_lvalue_const(),
        )) && ({
            __cpp2rust_tuple_equal_128(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_128(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_eq_129(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_tuple_equal_126(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn __cpp2rust_element_order_130(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __normal_iterator_operator_Spaceship_131(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_element_order_132(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return {
            __normal_iterator_operator_Spaceship_133(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_134(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_130(
                LvalueRef::bind(({ get_84(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_84(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_135(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_135(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_132(
                LvalueRef::bind(({ get_85(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_85(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_136(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_136(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return *libcc2rs::strong_ordering_equal().upgrade().deref();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_137(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_tuple_order_134(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
thread_local!(
    pub static disable_sized_range_138: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_139: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_140: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_141: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_142: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_143: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_144: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_145: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_146: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn __to_unsigned_like_147(mut t_: i64) -> u64 {
    return t_ as u64;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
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
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_initializer_list_unsigned_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_int__ref() -> bool {
        {
            {
                return true;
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
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<CxxVector<i8>>,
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_initializer_list_unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxInitializerList<u64>>,
    ) -> Ptr<u64> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { (*t_.upgrade().deref()).begin() };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ >,
    ) -> Ptr<u64> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ >>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_,
        >,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_int__18446744073709551615_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_span_int__18446744073709551615_::begin(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_int__18446744073709551615_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_span_int__18446744073709551615_::begin(LvalueRef::bind((t_).clone()))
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
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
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
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_initializer_list_unsigned_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_int__ref() -> bool {
        {
            {
                return true;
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
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<CxxVector<i8>>,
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_initializer_list_unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxInitializerList<u64>>,
    ) -> Ptr<u64> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { (*t_.upgrade().deref()).end() };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ >,
    ) -> Ptr<u64> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ >>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_,
        >,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_int__18446744073709551615_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_span_int__18446744073709551615_::end(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_int__18446744073709551615_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_span_int__18446744073709551615_::end(LvalueRef::bind((t_).clone())) };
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
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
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
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_initializer_list_unsigned_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_span_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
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
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i8>>,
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
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::size(
                        LvalueRef::bind((t_).clone()),
                    )
                };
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
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::size(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_initializer_list_unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxInitializerList<u64>>,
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
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::size ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::size(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_int__18446744073709551615_>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_span_int__18446744073709551615_::size(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_int__18446744073709551615_>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_span_int__18446744073709551615_::size(LvalueRef::bind((t_).clone()))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::size(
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
pub struct std_ranges___access__Empty {}
impl std_ranges___access__Empty {
    fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            return false;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return (*t_.upgrade().deref()).empty();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            return {
                std_ranges_ref_view_std_vector_char__std_allocator_char___::empty(LvalueRef::bind(
                    (t_).clone(),
                ))
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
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
    fn _S_noexcept_1_class_std_span_int__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_span_int__ref() -> bool {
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
    pub fn operator_call_2_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_int__18446744073709551615_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return { std_span_int__18446744073709551615_::data(LvalueRef::bind((t_).clone())) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_span_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_int__18446744073709551615_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            return { std_span_int__18446744073709551615_::data(LvalueRef::bind((t_).clone())) };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_148: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_149: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_150: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_151: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_152: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_empty_view_std_tuple____ {}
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
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____ {
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{}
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
pub struct std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_repeat_view_int__int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____
{}
thread_local!(
    pub static enable_view_153: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static enable_view_154: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
thread_local!(
    pub static enable_view_155: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
thread_local!(
    pub static enable_view_156: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
thread_local!(
    pub static enable_view_157: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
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
    pub static cbegin_158: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
thread_local!(
    pub static cend_159: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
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
                let __n: Value<isize> = Rc::new(RefCell::new(n_ as isize));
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
    pub fn operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        mut n_: i64,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) -> i64 {
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            let mut diff_: isize = {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((bound_).clone()).bind_lvalue_const(),
                    ((it_).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            };
            if diff_ == 0_isize {
                return n_;
            } else if if diff_ > 0_isize {
                (n_ as isize) >= diff_
            } else {
                (n_ as isize) <= diff_
            } {
                {
                    temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_0,
                            Constructor::construct(
                                __tmp_0.as_pointer(),
                                (((bound_).clone()).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (it_ ).clone() ) , ParameterObject::bind(__tmp_0.as_pointer()) , )
                    }
                };
                return ((n_ as isize) - diff_) as i64;
            } else if n_ != 0_i64 {
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    {}
                }
                std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (it_ ).clone() ) , n_ , ) ;
                return 0_i64;
            } else {
                std::hint::cold_path();
                return 0_i64;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static advance_160: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
impl std_ranges___distance_fn {
    pub fn operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) -> i64 {
        let this = this.const_cast();
        let r_ = r_.const_cast();
        {
            return ({
                std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(size_150.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
            }) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_3_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) -> i64 {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return ({
                std_ranges___access__Size :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref ( LvalueRef::bind(size_150.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
            }) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static distance_161: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___next_fn {}
impl std_ranges___next_fn {
    pub fn operator_call_4_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        x_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let x_ = x_.as_pointer();
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_1,
                    Constructor::construct(
                        __tmp_1.as_pointer(),
                        (((bound_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_160.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (x_ ).clone() ) , n_ , ParameterObject::bind(__tmp_1.as_pointer()) , )
            }
        };
        Constructor::construct(__return.clone(), (((x_).clone()).bind_rvalue(),));
        return;
    }
}
thread_local!(
    pub static next_162: Value<std_ranges___next_fn> =
        Rc::new(RefCell::new(<std_ranges___next_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_163: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, mut i_: Ptr< u64 > , mut s_: Ptr< u64 > , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write((i_ ).clone() ); field!(this, _M_end).write((s_ ).clone() ); std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub  fn constructor_5_2(this: Ptr<Self>, r_: LvalueRef<CxxInitializerList<u64> >, ) { let r_ = r_.as_pointer(); std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(this.clone(),   { std_ranges___access__Begin :: operator_call_2_class_std_initializer_list_unsigned_long__ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_initializer_list_unsigned_long__ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) }   ) ;
} }
thread_local!(
    static _S_store_size_164: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_
{}
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_ { pub  fn constructor_1(this: Ptr<Self>, mut _a0: u64 , ) { } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(8)] _M_begin : Ptr< u64 > , #[offset(8)] #[byte_size(8)] _M_end : Ptr< u64 > , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_ , }
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(Ptr::<u64>::null() ); field!(this, _M_end).write(Ptr::<u64>::null() ); std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> Ptr< u64 > { let this = this.const_cast(); return field!(this , _M_begin).cloned() ;
} pub fn end ( this: LvalueRef<Const<Self>> , ) -> Ptr< u64 > { let this = this.const_cast(); return field!(this , _M_end).cloned() ;
} }
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, i_: ParameterObject<RandomAccessIterator<i32> >, s_: ParameterObject<RandomAccessIterator<i32> >, ) { let i_ = i_.as_pointer(); let s_ = s_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); Constructor::construct( field_ptr!(this, _M_begin) , (((i_ ).clone()).bind_rvalue(),)) ;
Constructor::construct( field_ptr!(this, _M_end) , (((s_ ).clone()).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
thread_local!(
    static _S_store_size_165: Value<bool> = Rc::new(RefCell::new(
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
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(RandomAccessIterator::default() ); field!(this, _M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i32> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , _M_begin) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i32> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , _M_end) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); { return   { __to_unsigned_like_147 (   ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), (field_ptr!(this , _M_end) ).bind_lvalue_const(), (field_ptr!(this , _M_begin) ).bind_lvalue_const()); __r.as_pointer().read()} ) as i64   , ) }   ;
} panic!("ub: non-void function does not return a value") } }
thread_local!(
    pub static __is_subrange_166: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___min_fn {}
impl std_ranges___min_fn {
    pub fn operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ >,
        comp_: std_ranges_less,
        proj_: std_identity,
    ) -> u64 {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        let mut first_: Ptr<u64> = {
            std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
        };
        let mut last_: Ptr<u64> = {
            std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
        };
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        let result_: Value<u64> = Rc::new(RefCell::new(first_.read()));
        'loop_: while { (*first_.prefix_inc()).clone() } != { (last_).clone() } {
            let tmp_: Value<u64> = Rc::new(RefCell::new(first_.read()));
            if {
                __invoke_14(
                    LvalueRef::bind(comp_.as_pointer()),
                    LvalueRef::bind(
                        ({
                            __invoke_13(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(tmp_.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            __invoke_13(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(result_.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            } {
                (*result_.borrow_mut()) = *tmp_.borrow();
            }
        }
        return *result_.borrow();
    }
    pub fn operator_call_3_unsigned_long_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r_: ParameterObject<CxxInitializerList<u64>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) -> u64 {
        let r_ = r_.as_pointer();
        let this = this.const_cast();
        return {
            temporary!(__tmp_2: Value<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (this).clone();
                temporary!(__tmp_2, std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::constructor_5_2(__tmp_2.as_pointer(), LvalueRef::bind((r_ ).clone() )) );
                std_ranges___min_fn :: operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , comp_ , proj_ , )
            }
        };
    }
}
thread_local!(
    pub static min_167: Value<std_ranges___min_fn> =
        Rc::new(RefCell::new(<std_ranges___min_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___adjacent_find_fn {}
impl std_ranges___adjacent_find_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_6918_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        pred_: FnPtr<Generic>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        if Cpp17EqualityComparable::is_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            Constructor::construct(__return.clone(), (((first_).clone()).bind_rvalue(),));
            return;
        }
        object!(next_, RandomAccessIterator<i32>, |next_| {
            Constructor::construct(next_.clone(), (((first_).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (PrefixIncrement::prefix_increment((next_.as_pointer()).bind_lvalue()).as_pointer())
                .bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    __invoke_28(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_27(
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
                                __invoke_27(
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
                } {
                    Constructor::construct(__return.clone(), (((first_).clone()).bind_rvalue(),));
                    return;
                }
            }
            CopyAssignable::copy_assign(
                ((first_).clone()).bind_lvalue(),
                (next_.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        Constructor::construct(__return.clone(), ((next_.as_pointer()).bind_rvalue(),));
        return;
    }
}
thread_local!(
    pub static adjacent_find_168: Value<std_ranges___adjacent_find_fn> =
        Rc::new(RefCell::new(<std_ranges___adjacent_find_fn>::default()));
);
thread_local!(
    pub static dynamic_extent_169: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_span_int__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<i32>, mut count: usize) {
        field!(this, data_).write(if count == 0_usize {
            Ptr::<i32>::null()
        } else {
            { to_address_170((first).clone()) }
        });
        field!(this, size_).write(count);
        {
            std_span_int__18446744073709551615_::__check(count)
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_int__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_int__18446744073709551615_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl std_span_int__18446744073709551615_ {}
thread_local!(
    pub static __is_span_172: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_span_173: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_empty_view_std_tuple___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_empty_view_std_tuple____,
}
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32, i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32, i32) -> bool>::new(
            |mut x: i32, mut y: i32| -> bool {
                {
                    return (y % 3) != 0;
                }
            },
        ));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32, i32) -> bool>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32, i32) -> bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32, i8) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32, i8) -> i32>::new(
            |mut x: i32, mut c: i8| -> i32 {
                {
                    return x + (c as i32);
                }
            },
        ));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32, i8) -> i32>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32, i8) -> i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32, i8) -> i32>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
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
    pub fn operator_deref_13(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, _M_value));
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32, i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32, i32) -> i32>::new(
            |mut x: i32, mut y: i32| -> i32 {
                {
                    return x * y;
                }
            },
        ));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32, i32) -> i32>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32, i32) -> i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32, i32) -> i32>>> {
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
thread_local!(
    pub static empty_174: Value<std_ranges_empty_view_std_tuple___> =
        Rc::new(RefCell::new(<std_ranges_empty_view_std_tuple___>::default()));
);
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
}
thread_local!(
    pub static single_175: Value<std_ranges_views__Single> =
        Rc::new(RefCell::new(<std_ranges_views__Single>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______1_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_
{}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_3: Value<std_ranges_views__Chunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__Chunk::operator_call_1_class_std_vector_int__ref_long(
                    LvalueRef::bind(temporary!(
                        __tmp_3 = Rc::new(RefCell::new(<std_ranges_views__Chunk>::default()))
                    )),
                    LvalueRef::bind((r_).clone()),
                    field!(this, _M_arg).read() as i64,
                )
            }
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_4: Value<std_ranges_views__Slide > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__Slide::operator_call_1_class_std_vector_int__ref_long(
                    LvalueRef::bind(temporary!(
                        __tmp_4 = Rc::new(RefCell::new(<std_ranges_views__Slide>::default()))
                    )),
                    LvalueRef::bind((r_).clone()),
                    field!(this, _M_arg).read() as i64,
                )
            }
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_5: Value<std_ranges_views__Stride > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__Stride::operator_call_1_class_std_vector_int__ref_long(
                    LvalueRef::bind(temporary!(
                        __tmp_5 = Rc::new(RefCell::new(<std_ranges_views__Stride>::default()))
                    )),
                    LvalueRef::bind((r_).clone()),
                    field!(this, _M_arg).read() as i64,
                )
            }
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> bool > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,i32 ,) -> bool > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ > , r_: LvalueRef<CxxVector<i32> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_6: Value<std_ranges_views__ChunkBy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__ChunkBy :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_63_33__ref ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(<std_ranges_views__ChunkBy >::default() )))) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> i32 > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,i32 ,) -> i32 > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_7: Value<std_ranges_views__AdjacentTransform_2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_views__AdjacentTransform_2_ :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_82_24__ref ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(<std_ranges_views__AdjacentTransform_2_ >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) }   } ;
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
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___
{}
pub fn operator_bitor_181(
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_>,
) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_182(
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_>,
) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_183(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__Adjacent_2_>>,
) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return {
        std_ranges_views__Adjacent_2_::operator_call_1_class_std_vector_int__ref(
            LvalueRef::bind((self__).clone()),
            LvalueRef::bind((r_).clone()),
        )
    };
}
pub fn operator_bitor_184(
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_>,
) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_185(
    __return: Ptr< std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ >,
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}pub fn operator_bitor_186 ( r_: LvalueRef<CxxVector<i32> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ >, ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_187(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__AsRvalue>>,
) -> std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return {
        std_ranges_views__AsRvalue::operator_call_1_class_std_vector_int__ref(
            LvalueRef::bind((self__).clone()),
            LvalueRef::bind((r_).clone()),
        )
    };
}
pub fn operator_bitor_188(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__AsConst>>,
) -> std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return {
        std_ranges_views__AsConst::operator_call_1_class_std_vector_int__ref(
            LvalueRef::bind((self__).clone()),
            LvalueRef::bind((r_).clone()),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ {
    pub fn operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_82_24_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_::constructor_1_1(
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
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_::constructor_1_1(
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
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ {
    pub fn operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_63_33_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { }
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() );
        field!(this, _M_r).write((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<CxxVector<i32>>,
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(begin_148.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(end_149.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return {
            std_ranges___access__Size::operator_call_2_class_std_vector_int__ref(
                LvalueRef::bind(size_150.with(|v| v.as_pointer())),
                LvalueRef::bind(field!(this, _M_r).cloned()),
            )
        };
    }
}
impl std_ranges_ref_view_std_vector_char__std_allocator_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<i8>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() );
        field!(this, _M_r).write((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_char__std_allocator_char___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<CxxVector<i8>>,
}
impl std_ranges_ref_view_std_vector_char__std_allocator_char___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_vector_char__ref(
            LvalueRef::bind(begin_148.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_vector_char__ref(
            LvalueRef::bind(end_149.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            std_ranges___access__Empty::operator_call_2_class_std_vector_char__ref(
                LvalueRef::bind(empty_151.with(|v| v.as_pointer())),
                LvalueRef::bind(field!(this, _M_r).cloned()),
            )
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return {
            std_ranges___access__Size::operator_call_2_class_std_vector_char__ref(
                LvalueRef::bind(size_150.with(|v| v.as_pointer())),
                LvalueRef::bind(field!(this, _M_r).cloned()),
            )
        };
    }
}
impl std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<Const<CxxVector<i32>>>) {
        let t_ = t_.const_cast();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____ >::default() );
        field!(this, _M_r).write((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<CxxVector<i32>>,
}
impl std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(begin_148.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(end_149.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
}
thread_local!(
    pub static _S_has_simple_call_op_189: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_ref_view_std_vector_int__std_allocator_int___ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(
                        __v.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i8>>,
    ) -> std_ranges_ref_view_std_vector_char__std_allocator_char___ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_ref_view_std_vector_char__std_allocator_char___> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(
                        __v.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >, ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return (*r_.upgrade().deref()).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static all_190: Value<std_ranges_views__All> =
        Rc::new(RefCell::new(<std_ranges_views__All>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    #[offset(0)]
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >,
    ) {
        let other_ = other_.as_pointer();
        field!(this, _M_offset).write(-1_i32 as i64);
        assign!(*this = RvalueRef(other_));
    }
    pub fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, _M_offset).read() >= 0_i64;
    }
    pub fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __n: Value<isize> =
                    Rc::new(RefCell::new(field!(this, _M_offset).read() as isize));
                Addition::addition( __return.clone() , (temporary!(__tmp_8, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_8.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())
            }
        };
        return;
    }
    pub fn _M_set(
        this: LvalueRef<Self>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
        it_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) {
        let this = this.as_pointer();
        let r_ = r_.as_pointer();
        let it_ = it_.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs =   ( match (temporary!(__tmp_10, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_10.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) ),) { (tmp_9_,) => { {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((it_ ).clone()).bind_lvalue_const(), ((tmp_9_ ).clone()).bind_lvalue_const()); __r.as_pointer().read()} } } ) as i64   ;
            field!(this, _M_offset).write(__rhs)
        };
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); let other_ = other_.as_pointer(); field!(this , _M_offset) .write( field!(other_, _M_offset).read() ) ;
field!(other_, _M_offset) .write(   - 1_i32 as i64   ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
thread_local!(
    pub static __is_empty_view_191: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_empty_view_192: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_basic_string_view_193: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_iota_view_194: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_arity_195: Value<i32> = Rc::new(RefCell::new(2));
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
    pub fn operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______long ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >, mut n_ : i64 , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                n_ = libcc2rs::min(
                    {
                        std_ranges___distance_fn :: operator_call_3_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref ( LvalueRef::bind(distance_161.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                    },
                    n_,
                );
                object!(begin_, RandomAccessIterator<i32>, |begin_| {
                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , begin_.clone() , LvalueRef ::bind ( (r_ ).clone() ) , )
                });
                object!(end_, RandomAccessIterator<i32>, |end_| {
                    let __n: Value<isize> = Rc::new(RefCell::new(n_ as isize));
                    Addition::addition(
                        end_.clone(),
                        (begin_.as_pointer()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                {
                    {
                        {
                            {
                                temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                return {
                                    let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_11, Constructor::construct( __tmp_11.as_pointer() , ((begin_ .as_pointer() ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_12, Constructor::construct( __tmp_12.as_pointer() , ((end_ .as_pointer() ).bind_lvalue_const(),)) )) ) ;
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                };
                            };
                        }
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static take_196: Value<std_ranges_views__Take> =
        Rc::new(RefCell::new(<std_ranges_views__Take>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Counted {}
impl std_ranges_views__Counted {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        i_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) -> std_span_int__18446744073709551615_ {
        let i_ = i_.as_pointer();
        let this = this.const_cast();
        {
            return {
                let __v: Value<std_span_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_int__18446744073709551615_::constructor_2_1(
                    __v.as_pointer(),
                    { __normal_iterator_std___to_address_197(LvalueRef::bind((i_).clone())) },
                    n_ as usize,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static counted_198: Value<std_ranges_views__Counted> =
        Rc::new(RefCell::new(<std_ranges_views__Counted>::default()));
);
thread_local!(
    pub static elements_199: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_200: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn __tuple_transform_201 ( f_: LvalueRef<Const<std_ranges___access__Begin >>, tuple_: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f_ = f_.const_cast();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_13: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_13 = Rc::new(RefCell::new(lambda! ( Generic , { let f_ : Ptr< std_ranges___access__Begin > = (f_ ).clone() ;
} , | elts__0: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___ >>, elts__1: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___ >>, | -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let elts__0 = elts__0.const_cast(); let elts__1 = elts__1.const_cast(); return { temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_3_2(__v.as_pointer(), RvalueRef::bind(temporary!(__tmp_14,   { __invoke_4 ( __tmp_14.as_pointer() , LvalueRef ::bind ( (f_ ).clone() ) , LvalueRef ::bind ( (elts__0 ).clone() ) , ) }   ) ), RvalueRef::bind(temporary!(__tmp_15,   { __invoke_5 ( __tmp_15.as_pointer() , LvalueRef ::bind ( (f_ ).clone() ) , LvalueRef ::bind ( (elts__1 ).clone() ) , ) }   ) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} ) )));
            apply_110(
                RvalueRef::bind(__tmp_13.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_202(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_16: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_16 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i8>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_ref__char_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __invoke_7(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_8(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_111(
                RvalueRef::bind(__tmp_16.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_203(
    f_: LvalueRef<Const<std_ranges___access__Size>>,
    tuple_: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f_ = f_.const_cast();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_17: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_17 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<std_ranges___access__Size> = (f_).clone();
                    },
                    |elts__0: LvalueRef<
                        Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
                    >,
                     elts__1: LvalueRef<
                        Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
                    >|
                     -> std_tuple_unsigned_long__unsigned_long_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            temporary!(__tmp_18: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_19: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __v: Value<std_tuple_unsigned_long__unsigned_long_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_tuple_unsigned_long__unsigned_long_::constructor_3_1(
                                    __v.as_pointer(),
                                    RvalueRef::bind(temporary!(
                                        __tmp_18 = Rc::new(RefCell::new({
                                            __invoke_10(
                                                LvalueRef::bind((f_).clone()),
                                                LvalueRef::bind((elts__0).clone()),
                                            )
                                        }))
                                    )),
                                    RvalueRef::bind(temporary!(
                                        __tmp_19 = Rc::new(RefCell::new({
                                            __invoke_11(
                                                LvalueRef::bind((f_).clone()),
                                                LvalueRef::bind((elts__1).clone()),
                                            )
                                        }))
                                    )),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        };
                    }
                )))
            );
            apply_112(
                RvalueRef::bind(__tmp_17.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_204(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_20: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_20 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i32>>>|
                     -> std_tuple_int_ref__int_ref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_ref__int_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_ref__int_ref_::constructor_2_1(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __invoke_22(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_22(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_116(
                RvalueRef::bind(__tmp_20.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_205(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_21: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_21 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i8>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_ref__char_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __invoke_24(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_25(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_117(
                RvalueRef::bind(__tmp_21.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_206(
    f_: LvalueRef<Const<std_ranges___imove__IterMove>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_refref__char_refref_ {
    let f_ = f_.const_cast();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_22: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_22 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<std_ranges___imove__IterMove> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i8>>>|
                     -> std_tuple_int_refref__char_refref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_refref__char_refref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_refref__char_refref_::constructor_3_1(
                                __v.as_pointer(),
                                RvalueRef::bind(
                                    ({
                                        __invoke_29(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                RvalueRef::bind(
                                    ({
                                        __invoke_30(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_118(
                RvalueRef::bind(__tmp_22.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_207(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_23: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_23 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i8>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_ref__char_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __invoke_36(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_37(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_121(
                RvalueRef::bind(__tmp_23.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_208(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_24: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_24 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i8>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_ref__char_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __invoke_39(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_40(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_122(
                RvalueRef::bind(__tmp_24.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_transform_209(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.const_cast();
    return {
        temporary!(__tmp_25: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_25 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i32>>>|
                     -> std_tuple_int_ref__int_ref_ {
                        let elts__0 = elts__0.const_cast();
                        let elts__1 = elts__1.const_cast();
                        return {
                            let __v: Value<std_tuple_int_ref__int_ref_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_tuple_int_ref__int_ref_::constructor_2_1(
                                __v.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __invoke_44(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__0).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                                LvalueRef::bind(
                                    ({
                                        __invoke_44(
                                            LvalueRef::bind((f_).clone()),
                                            LvalueRef::bind((elts__1).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    }
                )))
            );
            apply_124(
                RvalueRef::bind(__tmp_25.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_for_each_210(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.as_pointer();
    {
        temporary!(__tmp_26: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_26 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<RandomAccessIterator<i32>>,
                     elts__1: LvalueRef<RandomAccessIterator<i8>>| {
                        let elts__0 = elts__0.as_pointer();
                        let elts__1 = elts__1.as_pointer();
                        {
                            {
                                __invoke_17(
                                    LvalueRef::bind((f_).clone()),
                                    LvalueRef::bind((elts__0).clone()),
                                )
                            };
                            {
                                __invoke_16(
                                    LvalueRef::bind((f_).clone()),
                                    LvalueRef::bind((elts__1).clone()),
                                )
                            }
                        };
                    }
                )))
            );
            apply_114(
                RvalueRef::bind(__tmp_26.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn __tuple_for_each_211(
    f_: RvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f_ = f_.as_pointer();
    let tuple_ = tuple_.as_pointer();
    {
        temporary!(__tmp_27: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_27 = Rc::new(RefCell::new(lambda!(
                    Generic,
                    {
                        let f_: Ptr<FnPtr<Generic>> = (f_).clone();
                    },
                    |elts__0: LvalueRef<RandomAccessIterator<i32>>,
                     elts__1: LvalueRef<RandomAccessIterator<i8>>| {
                        let elts__0 = elts__0.as_pointer();
                        let elts__1 = elts__1.as_pointer();
                        {
                            {
                                __invoke_20(
                                    LvalueRef::bind((f_).clone()),
                                    LvalueRef::bind((elts__0).clone()),
                                )
                            };
                            {
                                __invoke_19(
                                    LvalueRef::bind((f_).clone()),
                                    LvalueRef::bind((elts__1).clone()),
                                )
                            }
                        };
                    }
                )))
            );
            apply_115(
                RvalueRef::bind(__tmp_27.as_pointer()),
                LvalueRef::bind((tuple_).clone()),
            )
        }
    };
}
pub fn operator_eq_212(
    x_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    {
        return {
            operator_eq_129(
                LvalueRef::bind(field_ptr!(x_, _M_current)),
                LvalueRef::bind(field_ptr!(y_, _M_current)),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_213(
    x_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_137(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}pub fn operator_add_214 ( i_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>, mut n_ : i64 , ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
    let i_ = i_.const_cast();
    let r_ : Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(( *i_.upgrade().deref()  ).clone() )) ;
    std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_add_assign ( LvalueRef::bind(r_ .as_pointer() ) , n_ , ) ;
    return (*r_.borrow()).clone();
}
pub fn iter_move_215(
    i_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> std_tuple_int_refref__char_refref_ {
    let i_ = i_.const_cast();
    return {
        __tuple_transform_206(
            LvalueRef::bind(iter_move_1.with(|v| v.as_pointer())),
            LvalueRef::bind(field_ptr!(i_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , #[offset(0)] #[byte_size(16)] pub _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { pub  fn constructor_1(this: Ptr<Self>, mut current_: std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , ) { field!(this, __base).write(<std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() ); field!(this, _M_current).write((current_ ).clone() ); } pub fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::construct_1(field_ptr!(this, _M_current)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_tuple_int_ref__char_ref_ { let this = this.const_cast(); let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { } , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( (Indirection::indirection(((i_ ).clone()).bind_lvalue_const())).as_pointer() ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<i8> >>, | -> LvalueRef<i8 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( (Indirection::indirection(((i_ ).clone()).bind_lvalue_const())).as_pointer() ) ;
} ) )) ;
;
;
return   { __tuple_transform_202 ( LvalueRef ::bind ( f_ .as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > { let this = this.as_pointer(); { temporary!(__tmp_28: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_28 = Rc::new(RefCell::new(lambda! ( Generic , { } , | i_: LvalueRef<RandomAccessIterator<i8> >, | { let i_ = i_.as_pointer(); PrefixIncrement::prefix_increment(((i_ ).clone()).bind_lvalue()).as_pointer() ;
} , | i_: LvalueRef<RandomAccessIterator<i32> >, | { let i_ = i_.as_pointer(); PrefixIncrement::prefix_increment(((i_ ).clone()).bind_lvalue()).as_pointer() ;
} ) ))); __tuple_for_each_211 ( RvalueRef ::bind ( __tmp_28.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , x_ : i64 , ) -> LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > { let this = this.as_pointer(); let x_ : Value<i64 >  = Rc::new(RefCell::new(x_)) ;
let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { let x_ : Ptr< i64 > = x_ .as_pointer() ;
} , | i_: LvalueRef<RandomAccessIterator<i8> >, | { let i_ = i_.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new(   (x_.read()) as isize    )); AdditionAssignment::addition_assignment(((i_ ).clone()).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
} , | i_: LvalueRef<RandomAccessIterator<i32> >, | { let i_ = i_.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new(   (x_.read()) as isize    )); AdditionAssignment::addition_assignment(((i_ ).clone()).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
} ) )) ;
;
;
  { __tuple_for_each_210 ( LvalueRef ::bind ( f_ .as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_index ( this: LvalueRef<Const<Self>> , n_ : i64 , ) -> std_tuple_int_ref__char_ref_ { let this = this.const_cast(); let n_ : Value<i64 >  = Rc::new(RefCell::new(n_)) ;
let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { let n_ : Ptr< i64 > = n_ .as_pointer() ;
} , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new(   (n_.read()) as isize    )); Subscripting::subscripting(((i_ ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<i8> >>, | -> LvalueRef<i8 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new(   (n_.read()) as isize    )); Subscripting::subscripting(((i_ ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) ;
} ) )) ;
;
;
return   { __tuple_transform_207 ( LvalueRef ::bind ( f_ .as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ;
} }
impl IteratorTraits for std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { type DifferenceType = i64 ; type ValueType = std_tuple_int__char_ ; type Pointer = () ; type Reference = std_tuple_int_ref__char_ref_ ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_216(
    x_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_137(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , #[offset(0)] #[byte_size(16)] pub _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { pub fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::construct_1(field_ptr!(this, _M_current)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_tuple_int_ref__char_ref_ { let this = this.const_cast(); let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { } , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( (Indirection::indirection(((i_ ).clone()).bind_lvalue_const())).as_pointer() ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<i8> >>, | -> LvalueRef<i8 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( (Indirection::indirection(((i_ ).clone()).bind_lvalue_const())).as_pointer() ) ;
} ) )) ;
;
;
return   { __tuple_transform_208 ( LvalueRef ::bind ( f_ .as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ;
} }
impl IteratorTraits for std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { type DifferenceType = i64 ; type ValueType = std_tuple_int__char_ ; type Pointer = () ; type Reference = std_tuple_int_ref__char_ref_ ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ , #[offset(0)] #[byte_size(16)] _M_views : std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, views__0: std_ranges_ref_view_std_vector_int__std_allocator_int___ , views__1: std_ranges_ref_view_std_vector_char__std_allocator_char___ , ) { let views__0 : Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ >  = Rc::new(RefCell::new(views__0)) ;
let views__1 : Value<std_ranges_ref_view_std_vector_char__std_allocator_char___ >  = Rc::new(RefCell::new(views__1)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ >::default() ); std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_3_1(field_ptr!(this, _M_views), RvalueRef::bind(views__0 .as_pointer() ), RvalueRef::bind(views__1 .as_pointer() )) ;
} pub fn begin_4 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = this.const_cast(); return { let __v: Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_1(__v.as_pointer(),   { __tuple_transform_201 ( LvalueRef ::bind ( begin_148.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_views) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = this.const_cast(); { { return { temporary!(__tmp_29: Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_29 = Rc::new(RefCell::new(  { std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_add_214 ( LvalueRef ::bind ( __tmp_29.as_pointer() ) ,   ( { std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::size_8 ( LvalueRef::bind(this.clone()) , ) } ) as i64   , ) }   } ;
} } panic!("ub: non-void function does not return a value") } pub fn size_8 ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return { temporary!(__tmp_30: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_33: Value<std_tuple_unsigned_long__unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_30 = Rc::new(RefCell::new(lambda! ( Generic , { } , | mut sizes_0 : u64 , mut sizes_1 : u64 , | -> u64 { ;
;
return { temporary!(__tmp_32: Value<Box<[ u64 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_31: Value<CxxInitializerList<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_31 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_32 = Rc::new(RefCell::new(Box::<[_]>::from( [ sizes_0 , sizes_1 , ] ) ))).decay()  , 2) ))); std_ranges___min_fn :: operator_call_3_unsigned_long_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(min_167.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_31.as_pointer()) , <std_ranges_less >::default() , <std_identity >::default() , ) }   } ;
} ) ))); temporary!(__tmp_33 = Rc::new(RefCell::new(  { __tuple_transform_203 ( LvalueRef ::bind ( size_150.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_views) ) , ) }   ))); apply_113 ( RvalueRef ::bind ( __tmp_30.as_pointer() ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , ) }   } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Zip {}
impl std_ranges_views__Zip {
    pub fn operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( this: LvalueRef<Const<Self>> , ts__0: LvalueRef<CxxVector<i32> >, ts__1: LvalueRef<CxxVector<i8> >, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____{
        let this = this.const_cast();
        let ts__0 = ts__0.as_pointer();
        let ts__1 = ts__1.as_pointer();
        {
            return {
                let __v: Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((ts__0 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std_ranges_ref_view_std_vector_char__std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((ts__1 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static zip_217: Value<std_ranges_views__Zip> =
        Rc::new(RefCell::new(<std_ranges_views__Zip>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_
{}
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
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
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_
{}
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub fn operator_eq_218(
    x_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_212(
            LvalueRef::bind(field_ptr!(x_, _M_inner)),
            LvalueRef::bind(field_ptr!(y_, _M_inner)),
        )
    };
}
pub fn operator_cmp_219(
    x_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_213(
            LvalueRef::bind(field_ptr!(x_, _M_inner)),
            LvalueRef::bind(field_ptr!(y_, _M_inner)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > , #[offset(8)] #[byte_size(16)] _M_inner : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ , }
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ {  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >, mut inner_: std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ , ) { let parent_ = parent_.as_pointer(); field!(this, __base).write(<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ >::default() ); field!(this, _M_parent).write( (parent_ ).clone()  ); field!(this, _M_inner).write((inner_ ).clone() ); } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____>::null() ); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_2(field_ptr!(this, _M_inner)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return { temporary!(__tmp_34: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_34 = Rc::new(RefCell::new(lambda! ( Generic , { let this_ : Value<Ptr< std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<i8> >>, | -> i32 { let iters__0 = iters__0.const_cast(); let iters__1 = iters__1.const_cast(); return   { __invoke_32 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ :: operator_deref_12 ( LvalueRef::bind({ field_ptr!(field!( *this_.borrow()  , _M_parent).cloned() , _M_fun)  }) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__0 ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ;
} ) ))); apply_119 ( RvalueRef ::bind ( __tmp_34.as_pointer() ) , LvalueRef ::bind ( field_ptr!(field_ptr!(this , _M_inner) , _M_current) ) , ) }   } ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > { let this = this.as_pointer(); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_inc_6 ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_220(
    x_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_213(
            LvalueRef::bind(field_ptr!(x_, _M_inner)),
            LvalueRef::bind(field_ptr!(y_, _M_inner)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > , #[offset(8)] #[byte_size(16)] _M_inner : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ , }
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ >::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____>::null() ); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_2(field_ptr!(this, _M_inner)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return { temporary!(__tmp_35: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_35 = Rc::new(RefCell::new(lambda! ( Generic , { let this_ : Value<Ptr< std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<i8> >>, | -> i32 { let iters__0 = iters__0.const_cast(); let iters__1 = iters__1.const_cast(); return   { __invoke_42 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ :: operator_deref_13 ( LvalueRef::bind({ field_ptr!(field!( *this_.borrow()  , _M_parent).cloned() , _M_fun)  }) , ) }   ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__0 ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ;
} ) ))); apply_123 ( RvalueRef ::bind ( __tmp_35.as_pointer() ) , LvalueRef ::bind ( field_ptr!(field_ptr!(this , _M_inner) , _M_current) ) , ) }   } ;
} }
impl IteratorTraits for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ , #[offset(0)] #[byte_size(16)] _M_zip : std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, fun_: FnPtr<fn(i32 ,i8 ,) -> i32 > , mut views__1: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut views__2: std_ranges_ref_view_std_vector_char__std_allocator_char___ , ) { let fun_ : Value<FnPtr<fn(i32 ,i8 ,) -> i32 > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ >::default() ); std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(field_ptr!(this, _M_zip), (views__1 ).clone() , (views__2 ).clone() ) ;
} pub fn begin_3 ( this: LvalueRef<Self> , ) -> std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(field_ptr!(this , _M_zip) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_5 ( this: LvalueRef<Self> , ) -> std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { let this = this.as_pointer(); { return { let __v: Value<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind(field_ptr!(this , _M_zip) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__ZipTransform {}
impl std_ranges_views__ZipTransform {
    pub fn operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_73_34__class_std_vector_int__ref_class_std_vector_char__ref ( this: LvalueRef<Const<Self>> , f_: RvalueRef<FnPtr<fn(i32 ,i8 ,) -> i32 > >, ts__1: LvalueRef<CxxVector<i32> >, ts__2: LvalueRef<CxxVector<i8> >, ) -> std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____{
        let this = this.const_cast();
        let f_ = f_.as_pointer();
        let ts__1 = ts__1.as_pointer();
        let ts__2 = ts__2.as_pointer();
        {
            return {
                let __v: Value<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(__v.as_pointer(), { (*f_.upgrade().deref()) .move_from()  }, { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((ts__1 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std_ranges_ref_view_std_vector_char__std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((ts__2 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static zip_transform_221: Value<std_ranges_views__ZipTransform> =
        Rc::new(RefCell::new(<std_ranges_views__ZipTransform>::default()));
);
pub fn operator_eq_222(
    x_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (({ array_back_223(LvalueRef::bind(field_ref!(x_, _M_current).as_pointer())) })
            .const_cast())
        .bind_lvalue_const(),
        (({ array_back_223(LvalueRef::bind(field_ref!(y_, _M_current).as_pointer())) })
            .const_cast())
        .bind_lvalue_const(),
    );
}
pub fn operator_cmp_224(
    x_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(
                ({ array_back_223(LvalueRef::bind(field_ref!(x_, _M_current).as_pointer())) })
                    .const_cast(),
            ),
            LvalueRef::bind(
                ({ array_back_223(LvalueRef::bind(field_ref!(y_, _M_current).as_pointer())) })
                    .const_cast(),
            ),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub _M_current: Box<[RandomAccessIterator<i32>]>,
}
impl std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        field!(this, _M_current).write(Box::<[RandomAccessIterator<i32>]>::from(
            std::array::from_fn::<_, 2, _>(|_| RandomAccessIterator::default()),
        ));
        {
            let __begin1: Value<Ptr<RandomAccessIterator<i32>>> = Rc::new(RefCell::new({
                array_begin_225(LvalueRef::bind(field_ref!(this, _M_current).as_pointer()))
            }));
            let __end1: Value<Ptr<RandomAccessIterator<i32>>> = Rc::new(RefCell::new({
                array_end_226(LvalueRef::bind(field_ref!(this, _M_current).as_pointer()))
            }));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let i_: Ptr<RandomAccessIterator<i32>> = (*__begin1.borrow()).clone();
                CopyAssignable::copy_assign(
                    ((i_).clone()).bind_lvalue(),
                    ((first_).clone()).bind_lvalue_const(),
                )
                .as_pointer();
                {
                    temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_36,
                            Constructor::construct(
                                __tmp_36.as_pointer(),
                                (((last_).clone()).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_160.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (first_ ).clone() ) , 1_i64 , ParameterObject::bind(__tmp_36.as_pointer()) , )
                    }
                };
            }
        }
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut _a0: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2____as_sentinel,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        field!(this, _M_current).write(Box::<[RandomAccessIterator<i32>]>::from(
            std::array::from_fn::<_, 2, _>(|_| RandomAccessIterator::default()),
        ));
        {
            {
                let mut i_: usize = 0_usize;
                'loop_: while i_ < (2_u64 as usize) {
                    'for_body: {
                        CopyAssignable::copy_assign(
                            (field_ref!(this, _M_current).decay().offset(
                                ((2_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i_ as u64),
                            ))
                            .bind_lvalue(),
                            ((last_).clone()).bind_lvalue_const(),
                        )
                        .as_pointer();
                        {
                            temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                temporary!(
                                    __tmp_37,
                                    Constructor::construct(
                                        __tmp_37.as_pointer(),
                                        (((first_).clone()).bind_lvalue_const(),)
                                    )
                                );
                                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_160.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (last_ ).clone() ) ,   - 1_i32 as i64   , ParameterObject::bind(__tmp_37.as_pointer()) , )
                            }
                        };
                    }
                    i_.prefix_inc();
                }
            }
        }
    }
    pub fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(this: Ptr<Self>) {
        field!(this, _M_current).write(Box::<[RandomAccessIterator<i32>]>::from(
            std::array::from_fn::<_, 2, _>(|_| RandomAccessIterator::default()),
        ));
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_int_ref__int_ref_ {
        let this = this.const_cast();
        let f_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
            Generic,
            {},
            |i_: LvalueRef<Const<RandomAccessIterator<i32>>>| -> LvalueRef<i32> {
                let i_ = i_.const_cast();
                return LvalueRef::bind(
                    (Indirection::indirection(((i_).clone()).bind_lvalue_const())).as_pointer(),
                );
            }
        )));
        return {
            __tuple_transform_204(
                LvalueRef::bind(f_.as_pointer()),
                LvalueRef::bind(field_ref!(this, _M_current).as_pointer()),
            )
        };
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>
    {
        let this = this.as_pointer();
        {
            let __begin1: Value<Ptr<RandomAccessIterator<i32>>> = Rc::new(RefCell::new({
                array_begin_225(LvalueRef::bind(field_ref!(this, _M_current).as_pointer()))
            }));
            let __end1: Value<Ptr<RandomAccessIterator<i32>>> = Rc::new(RefCell::new({
                array_end_226(LvalueRef::bind(field_ref!(this, _M_current).as_pointer()))
            }));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let i_: Ptr<RandomAccessIterator<i32>> = (*__begin1.borrow()).clone();
                PrefixIncrement::prefix_increment(((i_).clone()).bind_lvalue()).as_pointer();
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = ();
    type Reference = std_tuple_int_ref__int_ref_;
    type IteratorCategory = InputIteratorTag;
}
pub fn operator_cmp_227(
    x_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(
                ({ array_back_223(LvalueRef::bind(field_ref!(x_, _M_current).as_pointer())) })
                    .const_cast(),
            ),
            LvalueRef::bind(
                ({ array_back_223(LvalueRef::bind(field_ref!(y_, _M_current).as_pointer())) })
                    .const_cast(),
            ),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub _M_current: Box<[RandomAccessIterator<i32>]>,
}
impl std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ {
    pub fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(this: Ptr<Self>) {
        field!(this, _M_current).write(Box::<[RandomAccessIterator<i32>]>::from(
            std::array::from_fn::<_, 2, _>(|_| RandomAccessIterator::default()),
        ));
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_int_ref__int_ref_ {
        let this = this.const_cast();
        let f_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
            Generic,
            {},
            |i_: LvalueRef<Const<RandomAccessIterator<i32>>>| -> LvalueRef<i32> {
                let i_ = i_.const_cast();
                return LvalueRef::bind(
                    (Indirection::indirection(((i_).clone()).bind_lvalue_const())).as_pointer(),
                );
            }
        )));
        return {
            __tuple_transform_209(
                LvalueRef::bind(f_.as_pointer()),
                LvalueRef::bind(field_ref!(this, _M_current).as_pointer()),
            )
        };
    }
}
impl IteratorTraits
    for std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = ();
    type Reference = std_tuple_int_ref__int_ref_;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2____as_sentinel {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ >::default() );
        field!(this, _M_base).write((base_).clone());
    }
    pub fn begin_4(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_38, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_38.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , ParameterObject::bind(temporary!(__tmp_39, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_39.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn end_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = this.const_cast();
        {
            {
                temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_2(__v.as_pointer(), <std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2____as_sentinel >::default() , ParameterObject::bind(temporary!(__tmp_40, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_40.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , ParameterObject::bind(temporary!(__tmp_41, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_41.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Adjacent_2_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__,
}
impl std_ranges_views__Adjacent_2_ {
    pub fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return {
                let __v: Value<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static adjacent_228: Value<std_ranges_views__Adjacent_2_> =
        Rc::new(RefCell::new(<std_ranges_views__Adjacent_2_>::default()));
);
pub fn operator_eq_229(
    x_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_222(
            LvalueRef::bind(field_ptr!(x_, _M_inner)),
            LvalueRef::bind(field_ptr!(y_, _M_inner)),
        )
    };
}
pub fn operator_cmp_230(
    x_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_224(
            LvalueRef::bind(field_ptr!(x_, _M_inner)),
            LvalueRef::bind(field_ptr!(y_, _M_inner)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ > , #[offset(8)] #[byte_size(16)] _M_inner : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ , }
impl std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ {  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ >, mut inner_: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ , ) { let parent_ = parent_.as_pointer(); field!(this, _M_parent).write( (parent_ ).clone()  ); field!(this, _M_inner).write((inner_ ).clone() ); } fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, _M_parent).write(Ptr::<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_>::null() ); std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_3(field_ptr!(this, _M_inner)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return { temporary!(__tmp_42: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_42 = Rc::new(RefCell::new(lambda! ( Generic , { let this_ : Value<Ptr< std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> i32 { let iters__0 = iters__0.const_cast(); let iters__1 = iters__1.const_cast(); return   { __invoke_34 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ :: operator_deref_12 ( LvalueRef::bind({ field_ptr!(field!( *this_.borrow()  , _M_parent).cloned() , _M_fun)  }) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__0 ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ;
} ) ))); apply_120 ( RvalueRef ::bind ( __tmp_42.as_pointer() ) , LvalueRef ::bind ( field_ref!(field_ptr!(this , _M_inner) , _M_current).as_pointer() ) , ) }   } ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > { let this = this.as_pointer(); std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_231(
    x_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_224(
            LvalueRef::bind(field_ptr!(x_, _M_inner)),
            LvalueRef::bind(field_ptr!(y_, _M_inner)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ > , #[offset(8)] #[byte_size(16)] _M_inner : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ , }
impl std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, _M_parent).write(Ptr::<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_>::null() ); std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_3(field_ptr!(this, _M_inner)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return { temporary!(__tmp_43: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_43 = Rc::new(RefCell::new(lambda! ( Generic , { let this_ : Value<Ptr< std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> i32 { let iters__0 = iters__0.const_cast(); let iters__1 = iters__1.const_cast(); return   { __invoke_46 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ :: operator_deref_13 ( LvalueRef::bind({ field_ptr!(field!( *this_.borrow()  , _M_parent).cloned() , _M_fun)  }) , ) }   ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__0 ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((iters__1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) }   ;
} ) ))); apply_125 ( RvalueRef ::bind ( __tmp_43.as_pointer() ) , LvalueRef ::bind ( field_ref!(field_ptr!(this , _M_inner) , _M_current).as_pointer() ) , ) }   } ;
} }
impl IteratorTraits for std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ , #[offset(0)] #[byte_size(8)] _M_inner : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ , }
impl std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , fun_: FnPtr<fn(i32 ,i32 ,) -> i32 > , ) { let fun_ : Value<FnPtr<fn(i32 ,i32 ,) -> i32 > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ >::default() ); std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::constructor_2(field_ptr!(this, _M_inner), (base_ ).clone() ) ;
} pub fn begin_3 ( this: LvalueRef<Self> , ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_5 ( this: LvalueRef<Self> , ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { let this = this.as_pointer(); { return { let __v: Value<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } }
thread_local!(
    pub static _S_arity_232: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_233: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__AdjacentTransform_2_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__,
}
impl std_ranges_views__AdjacentTransform_2_ {
    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_82_24__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, f_: LvalueRef<Const<FnPtr<fn(i32 ,i32 ,) -> i32 > >>, ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        {
            return {
                let __v: Value<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*f_.upgrade().deref()) .copy_from()  }) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static adjacent_transform_234: Value<std_ranges_views__AdjacentTransform_2_> = Rc::new(
        RefCell::new(<std_ranges_views__AdjacentTransform_2_>::default()),
    );
);
pub fn operator_eq_235(
    x_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_236(
    x_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_current: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
    #[offset(16)]
    _M_n: i64,
    #[offset(24)]
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    fn constructor_1(
        this: Ptr<Self>,
        mut parent_: Ptr<
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        >,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut missing_: i64,
    ) {
        let current_ = current_.as_pointer();
        Constructor::construct(
            field_ptr!(this, _M_current),
            (((current_).clone()).bind_lvalue_const(),),
        );
        std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , field_ptr!(this, _M_end) , LvalueRef ::bind ( field_ptr!(parent_ , _M_base) ) , ) ;
        field!(this, _M_n).write(field!(parent_, _M_n).read());
        field!(this, _M_missing).write(missing_);
    }
    fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_end).write(RandomAccessIterator::default());
        field!(this, _M_n).write(0_i64);
        field!(this, _M_missing).write(0_i64);
    }    pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return {
            temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = take_196.with(|v| v.as_pointer());
                temporary!(__tmp_44, std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__tmp_44.as_pointer(), ParameterObject::bind(temporary!(__tmp_45, Constructor::construct( __tmp_45.as_pointer() , ((field_ptr!(this , _M_current) ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_46, Constructor::construct( __tmp_46.as_pointer() , ((field_ptr!(this , _M_end) ).bind_lvalue_const(),)) )) ) );
                std_ranges_views__Take :: operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______long ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , field!(this , _M_n).read() , )
            }
        };
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = this.as_pointer();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_47: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                temporary!(
                    __tmp_47,
                    Constructor::construct(
                        __tmp_47.as_pointer(),
                        ((field_ptr!(this, _M_end)).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_160.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , field!(this , _M_n).read() , ParameterObject::bind(__tmp_47.as_pointer()) , )
            };
            field!(this, _M_missing).write(__rhs)
        };
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
pub fn operator_cmp_237(
    x_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_current: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
    #[offset(16)]
    _M_n: i64,
    #[offset(24)]
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_end).write(RandomAccessIterator::default());
        field!(this, _M_n).write(0_i64);
        field!(this, _M_missing).write(0_i64);
    }
}
impl IteratorTraits
    for std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(8)] _M_n : i64 , }
impl std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
        mut n_: i64,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((base_).clone());
        field!(this, _M_n).write(n_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub fn begin_5(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_48: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<
                    std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_48, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_48.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , 0_i64 ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn end_7(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            let mut missing_: i64 = (field!(this, _M_n).read()
                - (({
                    std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(distance_161.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }) % field!(this, _M_n).read()))
                % field!(this, _M_n).read();
            {
                temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<
                        std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_49, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_49.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , missing_ ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static _S_arity_238: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_239: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Chunk {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_,
}
impl std_ranges_views__Chunk {
    pub fn operator_call_1_class_std_vector_int__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut n_: i64,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            let __v: Value<
                std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_1(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , n_ ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static chunk_240: Value<std_ranges_views__Chunk> =
        Rc::new(RefCell::new(<std_ranges_views__Chunk>::default()));
);
thread_local!(
    static _S_last_elt_present_241: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn operator_eq_242(
    x_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    {
        return Cpp17EqualityComparable::is_equal(
            (field_ptr!(x_, _M_current)).bind_lvalue_const(),
            (field_ptr!(y_, _M_current)).bind_lvalue_const(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_243(
    x_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn operator_add_244(
    i_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    mut n_: i64,
) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    let i_ = i_.const_cast();
    let r_: Value<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_> =
        Rc::new(RefCell::new(i_.read()));
    std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_add_assign ( LvalueRef::bind(r_ .as_pointer() ) , n_ , ) ;
    return (*r_.borrow()).clone();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ { #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(0)] #[byte_size(1)] _M_last_elt : std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ , #[offset(8)] _M_n : i64 , }
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    fn constructor_1(
        this: Ptr<Self>,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) {
        let current_ = current_.as_pointer();
        Constructor::construct(
            field_ptr!(this, _M_current),
            (((current_).clone()).bind_lvalue_const(),),
        );
        field!(this, _M_last_elt).write(<std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ >::default() );
        field!(this, _M_n).write(n_);
    }
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(this: Ptr<Self>) {
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_last_elt).write(<std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ >::default() );
        field!(this, _M_n).write(0_i64);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> std_span_int__18446744073709551615_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                temporary!(
                    __tmp_50,
                    Constructor::construct(
                        __tmp_50.as_pointer(),
                        ((field_ptr!(this, _M_current)).bind_lvalue_const(),)
                    )
                );
                std_ranges_views__Counted :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(counted_198.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_50.as_pointer()) , field!(this , _M_n).read() , )
            };
        };
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, _M_current)).bind_lvalue())
            .as_pointer();
        {}
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut x_: i64,
    ) -> LvalueRef<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = this.as_pointer();
        {
            let __n: Value<isize> = Rc::new(RefCell::new(x_ as isize));
            AdditionAssignment::addition_assignment(
                (field_ptr!(this, _M_current)).bind_lvalue(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        };
        {}
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = std_span_int__18446744073709551615_;
    type Pointer = ();
    type Reference = std_span_int__18446744073709551615_;
    type IteratorCategory = InputIteratorTag;
}
thread_local!(
    static _S_last_elt_present_245: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn operator_cmp_246(
    x_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ { #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(0)] #[byte_size(1)] _M_last_elt : std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ , #[offset(8)] _M_n : i64 , }
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(this: Ptr<Self>) {
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_last_elt).write(<std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ >::default() );
        field!(this, _M_n).write(0_i64);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> std_span_int__18446744073709551615_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_51: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                temporary!(
                    __tmp_51,
                    Constructor::construct(
                        __tmp_51.as_pointer(),
                        ((field_ptr!(this, _M_current)).bind_lvalue_const(),)
                    )
                );
                std_ranges_views__Counted :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(counted_198.with(|v| v.as_pointer()) ) , ParameterObject::bind(__tmp_51.as_pointer()) , field!(this , _M_n).read() , )
            };
        };
    }
}
impl IteratorTraits
    for std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = std_span_int__18446744073709551615_;
    type Pointer = ();
    type Reference = std_span_int__18446744073709551615_;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Sentinel {
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Sentinel {
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, _M_end).write(RandomAccessIterator::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(8)] _M_n : i64 , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ , #[offset(0)] #[byte_size(1)] _M_cached_end : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______1_ , }
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
        mut n_: i64,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((base_).clone());
        field!(this, _M_n).write(n_);
        field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ >::default() );
        field!(this, _M_cached_end).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______1_ >::default() );
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub fn begin_3(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_52: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<
                    std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_52, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_52.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , field!(this , _M_n).read() ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn end_5(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        return {
            temporary!(__tmp_53: Value<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_53 = Rc::new(RefCell::new({
                        std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_3 ( LvalueRef::bind(this.clone()) , )
                    }))
                );
                operator_add_244(
                    LvalueRef::bind(__tmp_53.as_pointer()),
                    ({
                        std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::size_7 ( LvalueRef::bind(this.clone()) , )
                    }) as i64,
                )
            }
        };
    }
    pub fn size_7(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        let mut sz_: i64 = (({
            std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(distance_161.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
        }) - field!(this, _M_n).read())
            + 1_i64;
        if sz_ < 0_i64 {
            sz_ = 0_i64;
        }
        return { __to_unsigned_like_147(sz_) };
    }
}
thread_local!(
    pub static _S_arity_247: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_248: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Slide {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_,
}
impl std_ranges_views__Slide {
    pub fn operator_call_1_class_std_vector_int__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut n_: i64,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            let __v: Value<
                std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_1(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , n_ ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static slide_249: Value<std_ranges_views__Slide> =
        Rc::new(RefCell::new(<std_ranges_views__Slide>::default()));
);
pub fn operator_eq_250(
    x_: LvalueRef<Const<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator >>,
    y_: LvalueRef<Const<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator >>,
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
#[byte_size(24)]
pub struct std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ > , #[offset(8)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(16)] #[byte_size(8)] _M_next : RandomAccessIterator<i32> , }
impl std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator {  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ >, current_: ParameterObject<RandomAccessIterator<i32> >, next_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); let next_ = next_.as_pointer(); let parent_ = parent_.as_pointer(); field!(this, _M_parent).write( (parent_ ).clone()  ); Constructor::construct( field_ptr!(this, _M_current) , (((current_ ).clone()).bind_lvalue_const(),)) ;
Constructor::construct( field_ptr!(this, _M_next) , (((next_ ).clone()).bind_lvalue_const(),)) ;
} fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, _M_parent).write(Ptr::<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__>::null() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_next).write(RandomAccessIterator::default() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { let this = this.const_cast(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } { temporary!(__tmp_54: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_54, Constructor::construct( __tmp_54.as_pointer() , ((field_ptr!(this , _M_current) ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_55, Constructor::construct( __tmp_55.as_pointer() , ((field_ptr!(this , _M_next) ).bind_lvalue_const(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } CopyAssignable::copy_assign((field_ptr!(this , _M_current) ).bind_lvalue(), (field_ptr!(this , _M_next) ).bind_lvalue_const()).as_pointer() ;
{ temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((field_ptr!(this , _M_next) ).bind_lvalue(), (temporary!(__tmp_56,   { temporary!(__tmp_57, Constructor::construct( __tmp_57.as_pointer() , ((field_ptr!(this , _M_current) ).bind_lvalue_const(),)) ); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::_M_find_next ( LvalueRef::bind(field!(this , _M_parent).cloned() ) , __tmp_56.as_pointer() , ParameterObject::bind(__tmp_57.as_pointer()) , ) }   )).bind_rvalue()).as_pointer() } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { type DifferenceType = i64 ; type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ; type Pointer = () ; type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(8)] #[byte_size(1)] _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ , #[offset(16)] #[byte_size(8)] _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ { fn _M_find_next ( this: LvalueRef<Self> , __return: Ptr< RandomAccessIterator<i32> > , current_ : ParameterObject<RandomAccessIterator<i32> > , ) { let current_ = current_.as_pointer(); let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } let pred_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { let this_ : Value<Ptr< std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | x_: LvalueRef<i32 >, y_: LvalueRef<i32 >, | -> bool { let x_ = x_.as_pointer(); let y_ = y_.as_pointer(); return ! (   { ({ (   *(  { std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ :: operator_deref_12 ( LvalueRef::bind({ field_ptr!( *this_.borrow()  , _M_pred)  }) , ) }   ).as_pointer().upgrade().deref()    ).clone() }) .call (  x_.read()  ,  y_.read()  , ) }   ) ;
} ) )) ;
;
;
object!(it_,  RandomAccessIterator<i32>  , |it_| { temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_59: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = adjacent_find_168.with(|v| v.as_pointer()) ; temporary!(__tmp_58, Constructor::construct( __tmp_58.as_pointer() , (((current_ ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_59, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_59.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges___adjacent_find_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_6918_21_ ( LvalueRef::bind(__object) , it_.clone() , ParameterObject::bind(__tmp_58.as_pointer()) , ParameterObject::bind(__tmp_59.as_pointer()) , { (*pred_.borrow()) .copy_from()  } , <std_identity >::default() , ) }    }); ;
;
{ temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_61: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = next_162.with(|v| v.as_pointer()) ; temporary!(__tmp_60, Constructor::construct( __tmp_60.as_pointer() , ((it_ .as_pointer() ).bind_lvalue_const(),)) ); temporary!(__tmp_61, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_61.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges___next_fn :: operator_call_4_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(__object) , __return.clone() , ParameterObject::bind(__tmp_60.as_pointer()) , 1_i64 , ParameterObject::bind(__tmp_61.as_pointer()) , ) }   } ;
return ;
;
} pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , pred_: FnPtr<fn(i32 ,i32 ,) -> bool > , ) { let pred_ : Value<FnPtr<fn(i32 ,i32 ,) -> bool > >  = Rc::new(RefCell::new(pred_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__::constructor_3(field_ptr!(this, _M_pred), RvalueRef::bind(pred_ .as_pointer() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } let it_ : Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(RandomAccessIterator::default() )) ;
;
;
if   { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   { { temporary!(__tmp_62: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((it_ .as_pointer() ).bind_lvalue(), (temporary!(__tmp_62,   { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , __tmp_62.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   )).bind_rvalue()).as_pointer() } ;
} else { { temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((it_ .as_pointer() ).bind_lvalue(), (temporary!(__tmp_63,   { let __object = this.clone(); temporary!(__tmp_64, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_64.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::_M_find_next ( LvalueRef::bind(__object) , __tmp_63.as_pointer() , ParameterObject::bind(__tmp_64.as_pointer()) , ) }   )).bind_rvalue()).as_pointer() } ;
  { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , LvalueRef ::bind ( it_ .as_pointer() ) , ) }   ;
} { temporary!(__tmp_65: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_66: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ), ParameterObject::bind(temporary!(__tmp_65, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_65.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , ParameterObject::bind(temporary!(__tmp_66, Constructor::construct( __tmp_66.as_pointer() , ((it_ .as_pointer() ).bind_lvalue_const(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { let this = this.as_pointer(); { { temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ), ParameterObject::bind(temporary!(__tmp_67, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_67.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , ParameterObject::bind(temporary!(__tmp_68, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_68.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pred).write({ (*_a0.upgrade().deref()) . _M_pred .clone() } ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
thread_local!(
    pub static _S_arity_251: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_252: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__ChunkBy {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_,
}
impl std_ranges_views__ChunkBy {
    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_63_33__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ >,
        r_: LvalueRef<CxxVector<i32>>,
        pred_: LvalueRef<Const<FnPtr<fn(i32, i32) -> bool>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let pred_ = pred_.const_cast();
        std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::constructor_2(__return.clone(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*pred_.upgrade().deref()) .copy_from()  }) ;
        return;
    }
}
thread_local!(
    pub static chunk_by_253: Value<std_ranges_views__ChunkBy> =
        Rc::new(RefCell::new(<std_ranges_views__ChunkBy>::default()));
);
pub fn operator_eq_254(
    x_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_current).read() } == { field!(y_, _M_current).read() };
}
pub fn operator_cmp_255(
    x_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_current).read()),
        &(field!(y_, _M_current).read()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_repeat_view_int__int___Iterator {
    #[offset(0)]
    #[byte_size(8)]
    _M_value: Ptr<i32>,
    #[offset(8)]
    _M_current: i32,
}
impl std_ranges_repeat_view_int__int___Iterator {
    fn constructor_1(this: Ptr<Self>, mut value_: Ptr<i32>, mut bound_: i32) {
        field!(this, _M_value).write((value_).clone());
        field!(this, _M_current).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub fn constructor_2(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, _M_value).cloned());
    }
    pub fn operator_inc_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_repeat_view_int__int___Iterator> {
        let this = this.as_pointer();
        field!(this, _M_current).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ranges_repeat_view_int__int___Iterator {
    type DifferenceType = i32;
    type ValueType = i32;
    type Pointer = ();
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std_ranges_repeat_view_int__int___Iterator {
    fn default() -> Self {
        {
            std_ranges_repeat_view_int__int___Iterator {
                _M_value: Ptr::<i32>::null(),
                _M_current: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_repeat_view_int__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_repeat_view_int__int__,
    #[offset(0)]
    #[byte_size(4)]
    _M_value: std_ranges___detail___box_int_,
    #[offset(4)]
    _M_bound: i32,
}
impl std_ranges_repeat_view_int__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, value_: RvalueRef<i32>, mut bound_: i32) {
        let value_ = value_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_repeat_view_int__int__>::default());
        std_ranges___detail___box_int_::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((value_).clone()),
        );
        field!(this, _M_bound).write(bound_);
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_repeat_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_repeat_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_repeat_view_int__int___Iterator::constructor_1(
                __v.as_pointer(),
                ({
                    std_ranges___detail___box_int_::operator_deref_13(LvalueRef::bind(field_ptr!(
                        this, _M_value
                    )))
                })
                .const_cast(),
                0_i32,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_6(this: LvalueRef<Const<Self>>) -> std_ranges_repeat_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_repeat_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_repeat_view_int__int___Iterator::constructor_1(
                __v.as_pointer(),
                ({
                    std_ranges___detail___box_int_::operator_deref_13(LvalueRef::bind(field_ptr!(
                        this, _M_value
                    )))
                })
                .const_cast(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Default for std_ranges_repeat_view_int__int_ {
    fn default() -> Self {
        {
            std_ranges_repeat_view_int__int_ {
                __base: <std_ranges_view_interface_std_ranges_repeat_view_int__int__>::default(),
                _M_value: <std_ranges___detail___box_int_>::default(),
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
pub struct std_ranges_views__Repeat {}
impl std_ranges_views__Repeat {
    pub fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        value_: RvalueRef<i32>,
        mut bound_: i32,
    ) -> std_ranges_repeat_view_int__int_ {
        let this = this.const_cast();
        let value_ = value_.as_pointer();
        return {
            let __v: Value<std_ranges_repeat_view_int__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_repeat_view_int__int_::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((value_).clone()),
                bound_,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static repeat_256: Value<std_ranges_views__Repeat> =
        Rc::new(RefCell::new(<std_ranges_views__Repeat>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ {}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ {
    fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ {}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ {
    fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub fn operator_eq_257(
    x_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_258(
    x_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_,
    #[offset(0)]
    #[byte_size(8)]
    _M_current: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
    #[offset(16)]
    _M_stride: i64,
    #[offset(24)]
    _M_missing: i64,
}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    fn constructor_1(
        this: Ptr<Self>,
        mut parent_: Ptr<
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        >,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut missing_: i64,
    ) {
        let current_ = current_.as_pointer();
        field!(this, __base).write(<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ >::default() );
        Constructor::construct(
            field_ptr!(this, _M_current),
            (((current_).clone()).bind_rvalue(),),
        );
        std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , field_ptr!(this, _M_end) , LvalueRef ::bind ( field_ptr!(parent_ , _M_base) ) , ) ;
        field!(this, _M_stride).write(field!(parent_, _M_stride).read());
        field!(this, _M_missing).write(missing_);
    }
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, __base).write(<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ >::default() );
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_end).write(RandomAccessIterator::default());
        field!(this, _M_stride).write(0_i64);
        field!(this, _M_missing).write(0_i64);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (Indirection::indirection((field_ptr!(this, _M_current)).bind_lvalue_const()))
                .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = this.as_pointer();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                temporary!(
                    __tmp_69,
                    Constructor::construct(
                        __tmp_69.as_pointer(),
                        ((field_ptr!(this, _M_end)).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(advance_160.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , field!(this , _M_stride).read() , ParameterObject::bind(__tmp_69.as_pointer()) , )
            };
            field!(this, _M_missing).write(__rhs)
        };
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_cmp_259(
    x_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_131(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_,
    #[offset(0)]
    #[byte_size(8)]
    _M_current: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
    #[offset(16)]
    _M_stride: i64,
    #[offset(24)]
    _M_missing: i64,
}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, __base).write(<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ >::default() );
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_end).write(RandomAccessIterator::default());
        field!(this, _M_stride).write(0_i64);
        field!(this, _M_missing).write(0_i64);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (Indirection::indirection((field_ptr!(this, _M_current)).bind_lvalue_const()))
                .as_pointer(),
        );
    }
}
impl IteratorTraits
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(8)] _M_stride : i64 , }
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
        mut stride_: i64,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((base_).clone());
        field!(this, _M_stride).write(stride_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub fn begin_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_70: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<
                    std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_70, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_70.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , 0_i64 ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn end_8(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            let mut missing_: i64 = (field!(this, _M_stride).read()
                - (({
                    std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(distance_161.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }) % field!(this, _M_stride).read()))
                % field!(this, _M_stride).read();
            {
                temporary!(__tmp_71: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_71, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_71.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , missing_ ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static _S_arity_260: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_261: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Stride {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_,
}
impl std_ranges_views__Stride {
    pub fn operator_call_1_class_std_vector_int__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut n_: i64,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            let __v: Value<
                std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_1(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , n_ ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static stride_262: Value<std_ranges_views__Stride> =
        Rc::new(RefCell::new(<std_ranges_views__Stride>::default()));
);
pub fn __cartesian_common_arg_end_263(
    __return: Ptr<RandomAccessIterator<i32>>,
    r_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
) {
    let r_ = r_.const_cast();
    {
        std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_264(
    x_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_137(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > , #[offset(8)] #[byte_size(16)] _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, _M_parent).write(Ptr::<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____>::null() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::construct_1(field_ptr!(this, _M_current)) ;
} }
impl IteratorTraits for std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { type DifferenceType = i64 ; type ValueType = std_tuple_int__char_ ; type Pointer = () ; type Reference = std_tuple_int_ref__char_ref_ ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_eq_265(
    x_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_129(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn operator_cmp_266(
    x_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_137(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > , #[offset(8)] #[byte_size(16)] _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ {  fn constructor_1(this: Ptr<Self>, parent_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, mut current_: std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , ) { let parent_ = parent_.const_cast(); field!(this, _M_parent).write( (parent_ ).clone()  ); field!(this, _M_current).write((current_ ).clone() ); } fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_2(this: Ptr<Self>, ) { field!(this, _M_parent).write(Ptr::<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____>::null() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::construct_1(field_ptr!(this, _M_current)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_tuple_int_ref__char_ref_ { let this = this.const_cast(); let f_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { } , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( (Indirection::indirection(((i_ ).clone()).bind_lvalue_const())).as_pointer() ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<i8> >>, | -> LvalueRef<i8 > { let i_ = i_.const_cast(); return LvalueRef ::bind ( (Indirection::indirection(((i_ ).clone()).bind_lvalue_const())).as_pointer() ) ;
} ) )) ;
;
;
return   { __tuple_transform_205 ( LvalueRef ::bind ( f_ .as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > { let this = this.as_pointer();   { std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::_M_next_14_1 ( LvalueRef::bind(this.clone()) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} fn _M_next_14_1 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let it_ : Ptr< RandomAccessIterator<i8> > = (  { get_81 ( LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ).as_pointer() ;
;
;
PrefixIncrement::prefix_increment(((it_ ).clone()).bind_lvalue()).as_pointer() ;
{ if { temporary!(__tmp_72: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Cpp17EqualityComparable::is_equal(((it_ ).clone()).bind_lvalue_const(), (temporary!(__tmp_72, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_72.as_pointer() , LvalueRef ::bind ( (  { get_83 ( LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_bases) ) , ) }   ).const_cast() ) , ) )).bind_lvalue_const()) } { { temporary!(__tmp_73: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign(((it_ ).clone()).bind_lvalue(), (temporary!(__tmp_73, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_73.as_pointer() , LvalueRef ::bind ( (  { get_83 ( LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_bases) ) , ) }   ).const_cast() ) , ) )).bind_rvalue()).as_pointer() } ;
  { std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::_M_next_14_0 ( LvalueRef::bind(this.clone()) , ) }   ;
} } } fn _M_next_14_0 ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let it_ : Ptr< RandomAccessIterator<i32> > = (  { get_80 ( LvalueRef ::bind ( field_ptr!(this , _M_current) ) , ) }   ).as_pointer() ;
;
;
PrefixIncrement::prefix_increment(((it_ ).clone()).bind_lvalue()).as_pointer() ;
{ } } }
impl IteratorTraits for std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { type DifferenceType = i64 ; type ValueType = std_tuple_int__char_ ; type Pointer = () ; type Reference = std_tuple_int_ref__char_ref_ ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ , #[offset(0)] #[byte_size(16)] _M_bases : std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { fn _S_difference_type ( ) -> i64 { return 0_i64 ;
} pub  fn constructor_2(this: Ptr<Self>, first_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , rest_: std_ranges_ref_view_std_vector_char__std_allocator_char___ , ) { let first_ : Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ >  = Rc::new(RefCell::new(first_)) ;
let rest_ : Value<std_ranges_ref_view_std_vector_char__std_allocator_char___ >  = Rc::new(RefCell::new(rest_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ >::default() ); std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_3_1(field_ptr!(this, _M_bases), RvalueRef::bind(first_ .as_pointer() ), RvalueRef::bind(rest_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = this.const_cast(); return { let __v: Value<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ),   { __tuple_transform_201 ( LvalueRef ::bind ( begin_148.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_bases) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_7 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = this.const_cast(); let mut its_ : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ =   { lambda! ( Generic , { let this_ : Value<Ptr< std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | mut _a0 : std_integer_sequence_unsigned_long__0_ , | -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { ;
;
let mut empty_tail_ : bool =   { std_ranges___access__Empty :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(empty_151.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (  { get_83 ( LvalueRef ::bind ( { field_ptr!( *this_.borrow()  , _M_bases)  } ) , ) }   ).const_cast() ) , ) }   ;
;
;
let first_ : Ptr< std_ranges_ref_view_std_vector_int__std_allocator_int___ > = (  { get_82 ( LvalueRef ::bind ( { field_ptr!( *this_.borrow()  , _M_bases)  } ) , ) }   ).const_cast() ;
;
;
return { temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_75: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_3_2(__v.as_pointer(), RvalueRef::bind(temporary!(__tmp_74, if empty_tail_ { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_74.as_pointer() , LvalueRef ::bind ( (first_ ).clone() ) , ) ;
} else {   { __cartesian_common_arg_end_263 ( __tmp_74.as_pointer() , LvalueRef ::bind ( (first_ ).clone() ) , ) }   ;
} ) ), RvalueRef::bind(temporary!(__tmp_75, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_75.as_pointer() , LvalueRef ::bind ( (  { get_83 ( LvalueRef ::bind ( { field_ptr!( *this_.borrow()  , _M_bases)  } ) , ) }   ).const_cast() ) , ) ) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} ) .spec::<fn(std_integer_sequence_unsigned_long__0_ ,) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >(0) .call ( <std_integer_sequence_unsigned_long__0_ >::default() , ) }   ;
;
;
return { let __v: Value<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_1(__v.as_pointer(), LvalueRef::bind((this ).clone() ), (its_ ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__CartesianProduct {}
impl std_ranges_views__CartesianProduct {
    pub fn operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( this: LvalueRef<Const<Self>> , ts__0: LvalueRef<CxxVector<i32> >, ts__1: LvalueRef<CxxVector<i8> >, ) -> std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____{
        let this = this.const_cast();
        let ts__0 = ts__0.as_pointer();
        let ts__1 = ts__1.as_pointer();
        {
            return {
                let __v: Value<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((ts__0 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std_ranges_ref_view_std_vector_char__std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((ts__1 ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static cartesian_product_267: Value<std_ranges_views__CartesianProduct> =
        Rc::new(RefCell::new(<std_ranges_views__CartesianProduct>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((base_).clone());
    }
    pub fn begin_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
    {
        let this = this.const_cast();
        {
            temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_76, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_76.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn end_8(
        this: LvalueRef<Const<Self>>,
    ) -> std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
    {
        let this = this.const_cast();
        {
            {
                temporary!(__tmp_77: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_77, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_77.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__AsRvalue {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_,
}
impl std_ranges_views__AsRvalue {
    pub fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return {
                let __v: Value<std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static as_rvalue_268: Value<std_ranges_views__AsRvalue> =
        Rc::new(RefCell::new(<std_ranges_views__AsRvalue>::default()));
);
pub fn operator_eq_269(
    x_: LvalueRef<
        Const<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_pos).read() } == { field!(y_, _M_pos).read() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_current: RandomAccessIterator<i32>,
    #[offset(8)]
    _M_pos: i64,
}
impl std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn constructor_1(
        this: Ptr<Self>,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut pos_: i64,
    ) {
        let current_ = current_.as_pointer();
        Constructor::construct(
            field_ptr!(this, _M_current),
            (((current_).clone()).bind_rvalue(),),
        );
        field!(this, _M_pos).write(pos_);
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_pos).write(0_i64);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_long__int_ref_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_tuple_long__int_ref_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_tuple_long__int_ref_::constructor_2_1(
                __v.as_pointer(),
                LvalueRef::bind(field_ptr!(this, _M_pos)),
                LvalueRef::bind(
                    (Indirection::indirection((field_ptr!(this, _M_current)).bind_lvalue_const()))
                        .as_pointer(),
                ),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, _M_current)).bind_lvalue())
            .as_pointer();
        field!(this, _M_pos).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = std_tuple_long__int_;
    type Pointer = ();
    type Reference = std_tuple_long__int_ref_;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    #[offset(0)]
    #[byte_size(8)]
    _M_current: RandomAccessIterator<i32>,
    #[offset(8)]
    _M_pos: i64,
}
impl std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, _M_current).write(RandomAccessIterator::default());
        field!(this, _M_pos).write(0_i64);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_long__int_ref_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_tuple_long__int_ref_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_tuple_long__int_ref_::constructor_2_1(
                __v.as_pointer(),
                LvalueRef::bind(field_ptr!(this, _M_pos)),
                LvalueRef::bind(
                    (Indirection::indirection((field_ptr!(this, _M_current)).bind_lvalue_const()))
                        .as_pointer(),
                ),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits
    for std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = std_tuple_long__int_;
    type Pointer = ();
    type Reference = std_tuple_long__int_ref_;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((base_).clone());
    }
    pub fn begin_4(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<
                    std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_78, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_148.with(|v| v.as_pointer()) ) , __tmp_78.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , 0_i64 ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }
    pub fn end_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = this.const_cast();
        {
            {
                temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_79, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_149.with(|v| v.as_pointer()) ) , __tmp_79.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ,   { std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(distance_161.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Enumerate {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_,
}
impl std_ranges_views__Enumerate {
    pub fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            let __v: Value<
                std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static enumerate_270: Value<std_ranges_views__Enumerate> =
        Rc::new(RefCell::new(<std_ranges_views__Enumerate>::default()));
);
thread_local!(
    pub static __is_ref_view_271: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__AsConst {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_,
}
impl std_ranges_views__AsConst {
    pub fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                {
                    {
                        {
                            return {
                                let __v: Value<
                                    std_ranges_ref_view_const_std_vector_int__std_allocator_int___,
                                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_ranges_ref_view_const_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            };
                        }
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static as_const_272: Value<std_ranges_views__AsConst> =
        Rc::new(RefCell::new(<std_ranges_views__AsConst>::default()));
);
thread_local!(
    pub static a_273: Value<CxxVector<i32>> = {
        let __static: Value<CxxVector<i32>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<i32>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct(
                __v.as_pointer(),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5])))).decay(),
                    5,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                a_273.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static b_274: Value<CxxVector<i8>> = {
        let __static: Value<CxxVector<i8>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct(
                __v.as_pointer(),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    (Rc::new(RefCell::new(Box::<[_]>::from([
                        'a' as i8, 'b' as i8, 'c' as i8,
                    ]))))
                    .decay(),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                b_274.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn test_zip_275() {
    {
        temporary!(__tmp_80: Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = temporary!(__tmp_80 = Rc::new(RefCell::new(  { std_ranges_views__Zip :: operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( LvalueRef::bind(zip_217.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a_273.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( b_274.with(|v| v.as_pointer()) ) , ) }   ))) ;
        let __begin1 : Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(  { std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(  { std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_212(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_276: Value<std_tuple_int_ref__char_ref_> = Rc::new(RefCell::new({
                    std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }));
                let x: Ptr<i32> =
                    ({ get_88(RvalueRef::bind(__decomp_276.as_pointer())) }).as_pointer();
                let y: Ptr<i8> =
                    ({ get_89(RvalueRef::bind(__decomp_276.as_pointer())) }).as_pointer();
                {
                    {
                        let mut __tmp_81 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_81));
                    };
                    {
                        let mut __tmp_82 = { y.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_82));
                    }
                };
            }
            std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_enumerate_277() {
    {
        temporary!(__tmp_83: Value<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        > = temporary!(
            __tmp_83 = Rc::new(RefCell::new({
                std_ranges_views__Enumerate::operator_call_1_class_std_vector_int__ref(
                    LvalueRef::bind(enumerate_270.with(|v| v.as_pointer())),
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                )
            }))
        );
        let __begin1: Value<
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_4 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        let __end1: Value<
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_6 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        'loop_: while !({
            operator_eq_269(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_278: Value<std_tuple_long__int_ref_> = Rc::new(RefCell::new({
                    std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }));
                let i: Ptr<i64> =
                    ({ get_90(RvalueRef::bind(__decomp_278.as_pointer())) }).as_pointer();
                let x: Ptr<i32> =
                    ({ get_91(RvalueRef::bind(__decomp_278.as_pointer())) }).as_pointer();
                {
                    {
                        let mut __tmp_84 = { i.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_84));
                    };
                    {
                        let mut __tmp_85 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_85));
                    }
                };
            }
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_9 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_chunk_279() {
    {
        temporary!(__tmp_88: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        > = temporary!(
            __tmp_86 = Rc::new(RefCell::new({
                temporary!(
                    __tmp_87 = Rc::new(RefCell::new({
                        temporary!(__tmp_88 = Rc::new(RefCell::new(2)));
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(chunk_240.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_88.as_pointer() ) , )
                    }))
                );
                operator_bitor_181(
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_87.as_pointer()),
                )
            }))
        );
        let __begin1: Value<
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_5(
                LvalueRef::bind((__range1).clone()),
            )
        }));
        let __end1: Value<
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_7(
                LvalueRef::bind((__range1).clone()),
            )
        }));
        'loop_: while !({
            operator_eq_235(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let c : Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(  { std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   )) ;
                {
                    object!(__begin2, RandomAccessIterator<i32>, |__begin2| ({
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(c .as_pointer() ) , __begin2.clone() , )
                    }));
                    object!(__end2, RandomAccessIterator<i32>, |__end2| ({
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(c .as_pointer() ) , __end2.clone() , )
                    }));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut x: i32 =
                            (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                                .read();
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                        };
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"|")))
                    });
                };
            }
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_slide_280() {
    {
        temporary!(__tmp_91: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_90: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        > = temporary!(
            __tmp_89 = Rc::new(RefCell::new({
                temporary!(
                    __tmp_90 = Rc::new(RefCell::new({
                        temporary!(__tmp_91 = Rc::new(RefCell::new(3)));
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(slide_249.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_91.as_pointer() ) , )
                    }))
                );
                operator_bitor_182(
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_90.as_pointer()),
                )
            }))
        );
        let __begin1: Value<
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_3(
                LvalueRef::bind((__range1).clone()),
            )
        }));
        let __end1: Value<
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_5(
                LvalueRef::bind((__range1).clone()),
            )
        }));
        'loop_: while !({
            operator_eq_242(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let c: Value<std_span_int__18446744073709551615_> = Rc::new(RefCell::new({
                    std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }));
                {
                    let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                        std_span_int__18446744073709551615_::begin(LvalueRef::bind(c.as_pointer()))
                    }));
                    let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                        std_span_int__18446744073709551615_::end(LvalueRef::bind(c.as_pointer()))
                    }));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut x: i32 = (*__begin2.borrow()).read();
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                        };
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"|")))
                    });
                };
            }
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_adjacent_281() {
    {
        temporary!(__tmp_92: Value<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_,
        > = temporary!(
            __tmp_92 = Rc::new(RefCell::new({
                operator_bitor_183(
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                    LvalueRef::bind(adjacent_228.with(|v| v.as_pointer())),
                )
            }))
        );
        let __begin1: Value<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        let __end1: Value<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        'loop_: while !({
            operator_eq_222(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_282: Value<std_tuple_int_ref__int_ref_> = Rc::new(RefCell::new({
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }));
                let x: Ptr<i32> =
                    ({ get_92(RvalueRef::bind(__decomp_282.as_pointer())) }).as_pointer();
                let y: Ptr<i32> =
                    ({ get_93(RvalueRef::bind(__decomp_282.as_pointer())) }).as_pointer();
                {
                    let mut __tmp_93 = { ({ x.read() } * { y.read() }) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_93));
                };
            }
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_stride_283() {
    {
        temporary!(__tmp_96: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        > = temporary!(
            __tmp_94 = Rc::new(RefCell::new({
                temporary!(
                    __tmp_95 = Rc::new(RefCell::new({
                        temporary!(__tmp_96 = Rc::new(RefCell::new(2)));
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(stride_262.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_96.as_pointer() ) , )
                    }))
                );
                operator_bitor_184(
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_95.as_pointer()),
                )
            }))
        );
        let __begin1: Value<
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_6 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        let __end1: Value<
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
        > = Rc::new(RefCell::new({
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_8(
                LvalueRef::bind((__range1).clone()),
            )
        }));
        'loop_: while !({
            operator_eq_257(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x : i32 =  (  { std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer().read()  ;
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                };
            }
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_cartesian_product_284() {
    {
        temporary!(__tmp_97: Value<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = temporary!(__tmp_97 = Rc::new(RefCell::new(  { std_ranges_views__CartesianProduct :: operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( LvalueRef::bind(cartesian_product_267.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( a_273.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( b_274.with(|v| v.as_pointer()) ) , ) }   ))) ;
        let __begin1 : Value<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(  { std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_5 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > = Rc::new(RefCell::new(  { std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_7 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_265(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_285: Value<std_tuple_int_ref__char_ref_> = Rc::new(RefCell::new({
                    std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }));
                let x: Ptr<i32> =
                    ({ get_88(RvalueRef::bind(__decomp_285.as_pointer())) }).as_pointer();
                let y: Ptr<i8> =
                    ({ get_89(RvalueRef::bind(__decomp_285.as_pointer())) }).as_pointer();
                {
                    {
                        let mut __tmp_98 = { x.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_98));
                    };
                    {
                        let mut __tmp_99 = { y.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_99));
                    }
                };
            }
            std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_chunk_by_286() {
    {
        temporary!(__tmp_102: Value<FnPtr<fn(i32 ,i32 ,) -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_100: Value<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ > = temporary!(__tmp_100,   { temporary!(__tmp_101 = Rc::new(RefCell::new(  { temporary!(__tmp_102 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,i32 ,) -> bool >::new ( | mut x : i32 , mut y : i32 , | -> bool { { return   ( y % 3 ) != 0   ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ :: operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_63_33_ ( LvalueRef::bind(field_ptr!(chunk_by_253.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_102.as_pointer() ) , ) }   ))); operator_bitor_185 ( __tmp_100.as_pointer() , LvalueRef ::bind ( a_273.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_101.as_pointer() ) , ) }   ) ;
        let __begin1 : Value<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator > = Rc::new(RefCell::new(  { std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::begin ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator > = Rc::new(RefCell::new(  { std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::end ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_250(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let g : Value<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(  { std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   )) ;
                {
                    object!(__begin2, RandomAccessIterator<i32>, |__begin2| ({
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(g .as_pointer() ) , __begin2.clone() , )
                    }));
                    object!(__end2, RandomAccessIterator<i32>, |__end2| ({
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(g .as_pointer() ) , __end2.clone() , )
                    }));
                    'loop_: for _ in Iterator::new(
                        (__begin2.as_pointer()).bind_lvalue(),
                        (__end2.as_pointer()).bind_lvalue_const(),
                    ) {
                        let mut x: i32 =
                            (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                                .read();
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                        };
                    }
                }
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"|")))
                    });
                };
            }
            std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator :: operator_inc_5 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_zip_transform_and_repeat_287() {
    {
        temporary!(__tmp_104: Value<FnPtr<fn(i32 ,i8 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ > = temporary!(__tmp_103 = Rc::new(RefCell::new(  { temporary!(__tmp_104 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,i8 ,) -> i32 >::new ( | mut x : i32 , mut c : i8 , | -> i32 { { return   x + ( c as i32 )   ;
} } ) ))); std_ranges_views__ZipTransform :: operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_73_34__class_std_vector_int__ref_class_std_vector_char__ref ( LvalueRef::bind(zip_transform_221.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_104.as_pointer() ) , LvalueRef ::bind ( a_273.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( b_274.with(|v| v.as_pointer()) ) , ) }   ))) ;
        let __begin1 : Value<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_3 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_5 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_218(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = {
                    std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                };
            }
            std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ :: operator_inc_5 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_106: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<std_ranges_repeat_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_ranges_repeat_view_int__int_> = temporary!(
            __tmp_105 = Rc::new(RefCell::new({
                temporary!(__tmp_106 = Rc::new(RefCell::new(7)));
                std_ranges_views__Repeat::operator_call_2_int_int(
                    LvalueRef::bind(repeat_256.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_106.as_pointer()),
                    2,
                )
            }))
        );
        let __begin1: Value<std_ranges_repeat_view_int__int___Iterator> = Rc::new(RefCell::new({
            std_ranges_repeat_view_int__int_::begin(LvalueRef::bind((__range1).clone()))
        }));
        let __end1: Value<std_ranges_repeat_view_int__int___Iterator> = Rc::new(RefCell::new({
            std_ranges_repeat_view_int__int_::end_6(LvalueRef::bind((__range1).clone()))
        }));
        'loop_: while !({
            operator_eq_254(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = ({
                    std_ranges_repeat_view_int__int___Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read();
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                };
            }
            std_ranges_repeat_view_int__int___Iterator::operator_inc_4(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn test_as_rvalue_and_as_const_288() {
    {
        temporary!(__tmp_109: Value<FnPtr<fn(i32 ,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ > = temporary!(__tmp_107 = Rc::new(RefCell::new(  { temporary!(__tmp_108 = Rc::new(RefCell::new(  { temporary!(__tmp_109 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,i32 ,) -> i32 >::new ( | mut x : i32 , mut y : i32 , | -> i32 { { return   x * y   ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ :: operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_82_24_ ( LvalueRef::bind(field_ptr!(adjacent_transform_234.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_109.as_pointer() ) , ) }   ))); operator_bitor_186 ( LvalueRef ::bind ( a_273.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_108.as_pointer() ) , ) }   ))) ;
        let __begin1 : Value<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_::begin_3 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_::end_5 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_229(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = {
                    std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(x));
                };
            }
            std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_110: Value<std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        > = temporary!(
            __tmp_110 = Rc::new(RefCell::new({
                operator_bitor_187(
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                    LvalueRef::bind(as_rvalue_268.with(|v| v.as_pointer())),
                )
            }))
        );
        let __begin1 : Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(  { std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_6 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(  { std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_3(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let x : Ptr< i32 > = (  { std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer() ;
                {
                    let mut __tmp_111 = { x.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_111));
                };
            }
            std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_11 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_112: Value<std_ranges_ref_view_const_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_ranges_ref_view_const_std_vector_int__std_allocator_int___> = temporary!(
            __tmp_112 = Rc::new(RefCell::new({
                operator_bitor_188(
                    LvalueRef::bind(a_273.with(|v| v.as_pointer())),
                    LvalueRef::bind(as_const_272.with(|v| v.as_pointer())),
                )
            }))
        );
        object!(__begin1, RandomAccessIterator<i32>, |__begin1| ({
            std_ranges_ref_view_const_std_vector_int__std_allocator_int___::begin(
                LvalueRef::bind((__range1).clone()),
                __begin1.clone(),
            )
        }));
        object!(__end1, RandomAccessIterator<i32>, |__end1| ({
            std_ranges_ref_view_const_std_vector_int__std_allocator_int___::end(
                LvalueRef::bind((__range1).clone()),
                __end1.clone(),
            )
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                let mut __tmp_113 = { x.read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_113));
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
        });
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_zip_275()
    };
    {
        test_enumerate_277()
    };
    {
        test_chunk_279()
    };
    {
        test_slide_280()
    };
    {
        test_adjacent_281()
    };
    {
        test_stride_283()
    };
    {
        test_cartesian_product_284()
    };
    {
        test_chunk_by_286()
    };
    {
        test_zip_transform_and_repeat_287()
    };
    {
        test_as_rvalue_and_as_const_288()
    };
    0
}
pub fn to_address_170(mut p: Ptr<i32>) -> Ptr<i32> {
    return (p).clone();
}
pub fn __normal_iterator_operator_Spaceship_131(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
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
pub fn __normal_iterator_operator_Spaceship_133(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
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
pub fn __normal_iterator_std___to_address_197(
    it: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> Ptr<i32> {
    let it = it.const_cast();
    return (Indirection::indirection(((it).clone()).bind_lvalue_const())).as_pointer();
}
pub fn array_begin_225(
    self_: LvalueRef<Box<[RandomAccessIterator<i32>]>>,
) -> Ptr<RandomAccessIterator<i32>> {
    let self_ = self_.as_pointer();
    return self_.decay();
}
pub fn array_end_226(
    self_: LvalueRef<Box<[RandomAccessIterator<i32>]>>,
) -> Ptr<RandomAccessIterator<i32>> {
    let self_ = self_.as_pointer();
    return (self_.decay()).offset((2_u64) as isize);
}
pub fn array_back_223(
    self_: LvalueRef<Const<Box<[RandomAccessIterator<i32>]>>>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let self_ = self_.const_cast();
    return LvalueRef::bind(self_.decay().offset((2_u64 as u64).wrapping_sub(1_u64)));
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
impl CopyAssignable for std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int__char_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__char_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__char_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_long__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_long__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_long__int_ref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_long__int_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_tuple_unsigned_long__unsigned_long_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_unsigned_long__unsigned_long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_unsigned_long__unsigned_long_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_unsigned_long__unsigned_long_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = default_sentinel_0.with(|_| ());
    let _ = iter_move_1.with(|_| ());
    let _ = in_place_index_2.with(|_| ());
    let _ = value_48.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_62.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_63.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_64.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_65.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_66.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_67.with(|_| ());
    let _ = __cpp2rust_tuple_dangles_68.with(|_| ());
    let _ = __cpp2rust_is_tuple_69.with(|_| ());
    let _ = __cpp2rust_is_tuple_70.with(|_| ());
    let _ = __cpp2rust_is_tuple_71.with(|_| ());
    let _ = __cpp2rust_is_tuple_72.with(|_| ());
    let _ = __cpp2rust_is_tuple_73.with(|_| ());
    let _ = __cpp2rust_is_tuple_74.with(|_| ());
    let _ = __cpp2rust_is_tuple_75.with(|_| ());
    let _ = __cpp2rust_is_tuple_76.with(|_| ());
    let _ = __cpp2rust_is_tuple_77.with(|_| ());
    let _ = __cpp2rust_is_tuple_78.with(|_| ());
    let _ = __cpp2rust_is_tuple_79.with(|_| ());
    let _ = disable_sized_range_138.with(|_| ());
    let _ = disable_sized_range_139.with(|_| ());
    let _ = disable_sized_range_140.with(|_| ());
    let _ = disable_sized_range_141.with(|_| ());
    let _ = disable_sized_range_142.with(|_| ());
    let _ = disable_sized_range_143.with(|_| ());
    let _ = disable_sized_range_144.with(|_| ());
    let _ = disable_sized_range_145.with(|_| ());
    let _ = enable_borrowed_range_146.with(|_| ());
    let _ = begin_148.with(|_| ());
    let _ = end_149.with(|_| ());
    let _ = size_150.with(|_| ());
    let _ = empty_151.with(|_| ());
    let _ = data_152.with(|_| ());
    let _ = enable_view_153.with(|_| ());
    let _ = enable_view_154.with(|_| ());
    let _ = enable_view_155.with(|_| ());
    let _ = enable_view_156.with(|_| ());
    let _ = enable_view_157.with(|_| ());
    let _ = cbegin_158.with(|_| ());
    let _ = cend_159.with(|_| ());
    let _ = advance_160.with(|_| ());
    let _ = distance_161.with(|_| ());
    let _ = next_162.with(|_| ());
    let _ = prev_163.with(|_| ());
    let _ = _S_store_size_164.with(|_| ());
    let _ = _S_store_size_165.with(|_| ());
    let _ = __is_subrange_166.with(|_| ());
    let _ = min_167.with(|_| ());
    let _ = adjacent_find_168.with(|_| ());
    let _ = dynamic_extent_169.with(|_| ());
    let _ = __is_span_172.with(|_| ());
    let _ = __is_span_173.with(|_| ());
    let _ = empty_174.with(|_| ());
    let _ = single_175.with(|_| ());
    let _ = _S_has_simple_call_op_189.with(|_| ());
    let _ = all_190.with(|_| ());
    let _ = __is_empty_view_191.with(|_| ());
    let _ = __is_empty_view_192.with(|_| ());
    let _ = __is_basic_string_view_193.with(|_| ());
    let _ = __is_iota_view_194.with(|_| ());
    let _ = _S_arity_195.with(|_| ());
    let _ = take_196.with(|_| ());
    let _ = counted_198.with(|_| ());
    let _ = elements_199.with(|_| ());
    let _ = elements_200.with(|_| ());
    let _ = zip_217.with(|_| ());
    let _ = zip_transform_221.with(|_| ());
    let _ = adjacent_228.with(|_| ());
    let _ = _S_arity_232.with(|_| ());
    let _ = _S_has_simple_extra_args_233.with(|_| ());
    let _ = adjacent_transform_234.with(|_| ());
    let _ = _S_arity_238.with(|_| ());
    let _ = _S_has_simple_extra_args_239.with(|_| ());
    let _ = chunk_240.with(|_| ());
    let _ = _S_last_elt_present_241.with(|_| ());
    let _ = _S_last_elt_present_245.with(|_| ());
    let _ = _S_arity_247.with(|_| ());
    let _ = _S_has_simple_extra_args_248.with(|_| ());
    let _ = slide_249.with(|_| ());
    let _ = _S_arity_251.with(|_| ());
    let _ = _S_has_simple_extra_args_252.with(|_| ());
    let _ = chunk_by_253.with(|_| ());
    let _ = repeat_256.with(|_| ());
    let _ = _S_arity_260.with(|_| ());
    let _ = _S_has_simple_extra_args_261.with(|_| ());
    let _ = stride_262.with(|_| ());
    let _ = cartesian_product_267.with(|_| ());
    let _ = as_rvalue_268.with(|_| ());
    let _ = enumerate_270.with(|_| ());
    let _ = __is_ref_view_271.with(|_| ());
    let _ = as_const_272.with(|_| ());
    let _ = a_273.with(|_| ());
    let _ = b_274.with(|_| ());
}
