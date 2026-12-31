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
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *mut i32);
        return RvalueRef::bind(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: u8,
}
pub static mut default_sentinel_0: std::cell::LazyCell<std_default_sentinel_t> =
    std::cell::LazyCell::new(|| unsafe { <std_default_sentinel_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let base = (base.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); Constructor::construct((&raw mut (*this).base_), ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); Constructor::construct((__return), ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<libc::c_char > { let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); object!(position, (RandomAccessIterator<libc::c_char> ), |position| Constructor::construct((position), ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ ); PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { type DifferenceType = isize ; type ValueType = libc::c_char ; type Pointer = *mut libc::c_char ; type Reference = LvalueRef<libc::c_char >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_list_iterator_int__false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__);
        let mut position: std___cpp2rust_list_iterator_int__false_ = (*this).base_;
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
            &raw mut position,
        ));
        return LvalueRef::bind(
            &mut (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> {
        let this =
            (this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_list_iterator_int__false__);
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__);
    let b = (b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__);
    return {
        temporary!(__tmp_0: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_0 = std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            temporary!(
                __tmp_1 = std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
            operator_eq_2(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        })
    };
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    let b = (b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ );
    return {
        temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn make_reverse_iterator_4(
    mut it: std___cpp2rust_list_iterator_int__false_,
) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    return {
        let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ =
            ZeroInitialization::zero_init();
        std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::constructor_2(
            &raw mut __v,
            it,
        );
        __v
    };
}pub unsafe fn make_reverse_iterator_5 ( it : ParameterObject<RandomAccessIterator<libc::c_char> > , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let it = (it.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    {
        temporary!(__tmp_4: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_4, Constructor::construct((&raw mut __tmp_4), ((it ).bind_lvalue_const(),)) )) ) ;
            __v
        };
    };
}
pub static mut disable_sized_range_6: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_8: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_9: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_10: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_11: std::cell::LazyCell<bool> =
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
    unsafe fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_list_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_array_int__3__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool
    {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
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
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_basic_string_char____ref()
    -> bool {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
        {
            {
                return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * t_ ) . __base ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr()
            as *mut std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr()
            as *const std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ );
        {
            {
                return std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_list_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_list_int__std_allocator_int__>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_list_int__std_allocator_int__);
        {
            {
                return std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(
                    &raw mut (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_list_int__std_allocator_int___>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_list_int__std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_list_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_list_int__std_allocator_int___>>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_list_int__std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_list_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<[i32; 3]>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut [i32; 3]);
        {
            {
                return array_begin_12(LvalueRef::bind(t_));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_array_int__3__>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_array_int__3__);
        {
            {
                return std_ranges_ref_view_std_array_int__3__::begin(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_array_int__3__>>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_array_int__3__);
        {
            {
                return std_ranges_ref_view_std_array_int__3__::begin(LvalueRef::bind(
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
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return (*t_).as_mut_ptr().offset((0) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_intarr3arr_>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_intarr3arr_);
        {
            {
                return std_ranges_ref_view_intarr3arr_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_intarr3arr_>>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_intarr3arr_);
        {
            {
                return std_ranges_ref_view_intarr3arr_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        {
            {
                __return.write(RandomAccessIterator::Vec((*t_).as_mut_ptr()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            {
                std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            {
                std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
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
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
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
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ );
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__::begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ );
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const CxxVector<i32>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_owning_view_std_vector_int__std_allocator_int___::begin_9(
                    LvalueRef::bind(&raw mut (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ =
            (t_.as_ptr() as *const std_ranges_owning_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_owning_view_std_vector_int__std_allocator_int___::begin_11(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ );
        {
            {
                return std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >>, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ );
        {
            {
                return std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::begin_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_list_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_struct_std_array_int__3__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool
    {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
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
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_basic_string_char____ref()
    -> bool {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
        {
            {
                return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * t_ ) . __base ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr()
            as *mut std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr()
            as *const std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ );
        {
            {
                return std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_list_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_list_int__std_allocator_int__>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_list_int__std_allocator_int__);
        {
            {
                return std_list_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_list_int__std_allocator_int___>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_list_int__std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_list_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_list_int__std_allocator_int___>>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_list_int__std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_list_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<[i32; 3]>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut [i32; 3]);
        {
            {
                return array_end_13(LvalueRef::bind(t_));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_array_int__3__>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_array_int__3__);
        {
            {
                return std_ranges_ref_view_std_array_int__3__::end(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_array_int__3__>>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_array_int__3__);
        {
            {
                return std_ranges_ref_view_std_array_int__3__::end(LvalueRef::bind(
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
        let this = (this.as_ptr() as *const std_ranges___access__End);
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return (*t_).as_mut_ptr().offset((3 as usize) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_intarr3arr_>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_intarr3arr_);
        {
            {
                return std_ranges_ref_view_intarr3arr_::end(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_intarr3arr_>>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_intarr3arr_);
        {
            {
                return std_ranges_ref_view_intarr3arr_::end(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            {
                std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        {
            {
                std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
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
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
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
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ );
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__::end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ );
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const CxxVector<i32>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_owning_view_std_vector_int__std_allocator_int___::end_10(
                    LvalueRef::bind(&raw mut (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ =
            (t_.as_ptr() as *const std_ranges_owning_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_owning_view_std_vector_int__std_allocator_int___::end_12(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ );
        {
            {
                return std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >>, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ );
        {
            {
                return std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::end_10 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_struct_std_array_int__3__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool
    {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
        {
            {
                return false;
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
    unsafe fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<[i32; 3]>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut [i32; 3]);
        {
            {
                return 3;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_array_int__3__>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_array_int__3__);
        {
            {
                return std_ranges_ref_view_std_array_int__3__::size(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [i32; 3],
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        {
            return (3 as usize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_intarr3arr_>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_intarr3arr_);
        {
            {
                return std_ranges_ref_view_intarr3arr_::size(LvalueRef::bind(&raw const (*t_)));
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
    pub unsafe fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *const CxxVector<i32>);
        {
            {
                return (*t_).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        {
            {
                return std_ranges_owning_view_std_vector_int__std_allocator_int___::size_15(
                    LvalueRef::bind(&raw mut (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_vector_int__std_allocator_int___>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ =
            (t_.as_ptr() as *const std_ranges_owning_view_std_vector_int__std_allocator_int___);
        {
            {
                return std_ranges_owning_view_std_vector_int__std_allocator_int___::size_16(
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
pub static mut begin_14: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_15: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_16: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_17: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_18: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_intarr3arr__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___
{
    __empty: u8,
}
impl std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ { unsafe fn _M_derived_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ > { let this = (this.as_ptr() as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ ); const _: () = assert!(true , "derived_from<_Derived, view_interface<_Derived>>"); ;
;
const _: () = assert!(true , "view<_Derived>"); ;
;
return LvalueRef ::bind ( & mut ( * (derived_ptr!(this , std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ) ) ) ;
} pub unsafe fn empty_6 ( this: LvalueRef<Self> , ) -> bool { let this = (this.as_ptr() as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ ); return std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::_S_empty_4_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29__ ( LvalueRef ::bind ( ((std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::_M_derived_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ) ) , ) ;
} pub unsafe fn front_16 ( this: LvalueRef<Self> , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return LvalueRef ::bind ( { temporary!(__tmp_5: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator = ZeroInitialization::zero_init());& mut ( * ((std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( ((std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::_M_derived_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ) ) , ) ) ) ) ) , ) ).as_ptr() as *mut i32 ) ) } ) ;
} unsafe fn _S_empty_4_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29__ ( t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) -> bool { let t_ = (t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ); return { temporary!(__tmp_6: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator = ZeroInitialization::zero_init());temporary!(__tmp_7: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator = ZeroInitialization::zero_init());( { temporary!(__tmp_6 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( t_ ) , ) ); temporary!(__tmp_7 = std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( t_ ) , ) ); operator_eq_19 ( LvalueRef ::bind ( & mut __tmp_6 ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___
{
    __empty: u8,
}
impl std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ { unsafe fn _M_derived_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > { let this = (this.as_ptr() as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ ); const _: () = assert!(true , "derived_from<_Derived, view_interface<_Derived>>"); ;
;
const _: () = assert!(true , "view<_Derived>"); ;
;
return LvalueRef ::bind ( & mut ( * (derived_ptr!(this , std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__, __base) as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ) ) ) ;
} pub unsafe fn operator_index_20_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13__ ( this: LvalueRef<Self> , mut n_ : i64 , ) -> i32 { let this = (this.as_ptr() as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ ); return { temporary!(__tmp_8: std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ = ZeroInitialization::zero_init());std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_index ( LvalueRef::bind(& ( * (temporary!(__tmp_8 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( ((std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___::_M_derived_1 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ) ) , ) ) ) ) ) , n_ , ) } ;
} }
pub static mut enable_view_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_30: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_31: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_32: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_33: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_34: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_35: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut __is_initializer_list_36: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: u8,
}
impl std_ranges___advance_fn {
    pub unsafe fn operator_call_1_int_ptr(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<*mut i32>,
        mut n_: isize,
    ) {
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut *mut i32);
        {
            (*it_) = (*it_).wrapping_add(n_ as usize);
        }
    }
    pub unsafe fn operator_call_2_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<*mut i32>,
        mut bound_: *mut i32,
    ) {
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut *mut i32);
        {
            (*it_) = bound_;
        }
    }
    pub unsafe fn operator_call_3_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<*mut i32>,
        mut n_: isize,
        mut bound_: *mut i32,
    ) -> isize {
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut *mut i32);
        {
            let diff_: i64 = ((bound_ as usize)
                .wrapping_sub((*it_) as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64;
            if ((diff_) == (0_i64)) {
                return n_;
            } else if if ((diff_) > (0_i64)) {
                ((n_) >= (diff_ as isize))
            } else {
                ((n_) <= (diff_ as isize))
            } {
                std_ranges___advance_fn::operator_call_2_int_ptr_int_ptr(
                    LvalueRef::bind(&raw const (*this)),
                    LvalueRef::bind(it_),
                    bound_,
                );
                return (((n_ as i64) - (diff_)) as isize);
            } else if ((n_) != (0_isize)) {
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    {}
                }
                std_ranges___advance_fn::operator_call_1_int_ptr(
                    LvalueRef::bind(&raw const (*this)),
                    LvalueRef::bind(it_),
                    n_,
                );
                return 0_isize;
            } else {
                std::hint::cold_path();
                return 0_isize;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut advance_37: std::cell::LazyCell<std_ranges___advance_fn> =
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
    pub unsafe fn operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator(
        this: LvalueRef<Const<Self>>,
        mut first_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator,
        mut last_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_ranges___distance_fn);
        let mut n_: i64 = 0_i64;
        'loop_: while !({
            let _x_: *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  = & first_ ;
            operator_eq_19(LvalueRef::bind(_x_), LvalueRef::bind(&last_))
        }) {
            std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator :: operator_inc_8 ( LvalueRef::bind(&raw mut first_ ) , ) ;
            n_.prefix_inc();
        }
        return n_;
    }
    pub unsafe fn operator_call_3_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_ranges___distance_fn);
        let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ );
        {
            return ({
                let _first_: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( r_ ) , ) ;
                let _last_: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  = std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( r_ ) , ) ;
                std_ranges___distance_fn :: operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator ( LvalueRef::bind(&raw const ( ( * this ) ) ) , _first_ , _last_ , )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut distance_38: std::cell::LazyCell<std_ranges___distance_fn> =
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
    pub unsafe fn operator_call_4_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        mut x_: *mut i32,
        mut n_: isize,
        mut bound_: *mut i32,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges___next_fn);
        std_ranges___advance_fn::operator_call_3_int_ptr_int_ptr(
            LvalueRef::bind(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_37)),
            ),
            LvalueRef::bind(&mut x_),
            n_,
            bound_,
        );
        return x_;
    }
}
pub static mut next_39: std::cell::LazyCell<std_ranges___next_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___next_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: u8,
}
pub static mut prev_40: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub unsafe fn __invoke_41(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: LvalueRef<Const<i32>>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_42(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *mut i32);
    {
        return RvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int(
                LvalueRef::bind(&raw const (*f)),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_43(f: LvalueRef<*mut FnPtr<fn(i32) -> bool>>, args: RvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return reference_wrapper_operator_Call_44(LvalueRef::bind(f), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_45(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: RvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_46(f: LvalueRef<FnPtr<fn(i32) -> f64>>, args: LvalueRef<i32>) -> f64 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> f64>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_47(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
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
pub unsafe fn __invoke_48(f: LvalueRef<*mut FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return reference_wrapper_operator_Call_49(LvalueRef::bind(f), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_50(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_51(f: LvalueRef<*mut FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return reference_wrapper_operator_Call_52(LvalueRef::bind(f), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_53(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_54(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: LvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_55(
    f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    args: LvalueRef<Const<i32>>,
) -> i32 {
    let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_56(
    f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    args: LvalueRef<Const<i32>>,
) -> i32 {
    let f = (f.as_ptr() as *const FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_57(f: LvalueRef<Const<FnPtr<fn(i32) -> f64>>>, args: LvalueRef<i32>) -> f64 {
    let f = (f.as_ptr() as *const FnPtr<fn(i32) -> f64>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __is_normal_iterator_58: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_normal_iterator_59: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_iterator_60: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_iterator_61: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_move_iterator_62: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___
{
    pub in_: RandomAccessIterator<i32>,
    pub out: std_ostream_iterator_int__char__std_char_traits_char__,
}pub unsafe fn __copy_or_move_63 ( first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_ostream_iterator_int__char__std_char_traits_char__ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___{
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
                                        std_ostream_iterator_int__char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostream_iterator_int__char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut result_ ) , ) ).as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                                    }
                                    PrefixIncrement::prefix_increment((first_).bind_lvalue())
                                        .as_ptr();
                                    std_ostream_iterator_int__char__std_char_traits_char__ :: operator_inc_5 ( LvalueRef::bind(&raw mut result_ ) , ) ;
                                }
                                n_.prefix_dec();
                            }
                        }
                        return {
                            let mut __v: std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___  = ZeroInitialization::zero_init();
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
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_ostream_iterator_int_ ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_ostream_iterator_int__char__std_char_traits_char__ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___{
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___copy_fn);
        {
            temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_9,
                    Constructor::construct((&raw mut __tmp_9), ((first_).bind_rvalue(),))
                );
                temporary!(
                    __tmp_10,
                    Constructor::construct((&raw mut __tmp_10), ((last_).bind_rvalue(),))
                );
                __copy_or_move_63(
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                    result_,
                )
            });
        };
    }    pub unsafe fn operator_call_2_class_std_vector_int__ref_class_std_ostream_iterator_int_ ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, mut result_ : std_ostream_iterator_int__char__std_char_traits_char__ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___{
        let this = (this.as_ptr() as *const std_ranges___copy_fn);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_11,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))
                        ),
                        &raw mut __tmp_11,
                        LvalueRef::bind(r_),
                    )
                );
                temporary!(
                    __tmp_12,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))
                        ),
                        &raw mut __tmp_12,
                        LvalueRef::bind(r_),
                    )
                );
                std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_ostream_iterator_int_ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , ParameterObject::bind(& mut __tmp_11) , ParameterObject::bind(& mut __tmp_12) , result_ , )
            });
        };
    }
}
pub static mut copy_64: std::cell::LazyCell<std_ranges___copy_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___copy_fn>::default() });
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___find_if_fn {
    __empty: u8,
}
impl std_ranges___find_if_fn {
    pub unsafe fn operator_call_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_27_31__ ( this: LvalueRef<Const<Self>> , mut first_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , mut last_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , mut pred_ : *mut FnPtr<fn(i32 ,) -> bool > , mut proj_ : std_identity , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_{
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        'loop_: while {
            temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
            ( ! ( ( { let _x_: *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = & first_ ; operator_eq_65 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & last_ ) , ) } ) ) ) && ( ! ( ( __invoke_43 ( LvalueRef ::bind ( & mut pred_ ) , RvalueRef ::bind ( ((( { temporary!(__tmp_13 = std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const first_ ) , ) ); __invoke_42 ( LvalueRef ::bind ( & mut proj_ ) , RvalueRef ::bind ( & mut __tmp_13 ) , ) } ) ).as_ptr() as *mut i32 ) ) , ) as bool ) ) )
        } {
            std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut first_ ) , ) ;
        }
        return first_;
    }
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_61_29__(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut pred_: *mut FnPtr<fn(i32) -> bool>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        )) && (!(__invoke_48(
            LvalueRef::bind(&mut pred_),
            LvalueRef::bind(
                ((__invoke_47(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32),
            ),
        ) as bool))
        {
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_64_15__(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut pred_: *mut FnPtr<fn(i32) -> bool>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___find_if_fn);
        'loop_: while (NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        )) && (!(__invoke_51(
            LvalueRef::bind(&mut pred_),
            LvalueRef::bind(
                ((__invoke_47(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32),
            ),
        ) as bool))
        {
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct((__return), ((first_).bind_rvalue(),));
        return;
    }
}
pub static mut find_if_66: std::cell::LazyCell<std_ranges___find_if_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___find_if_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_67(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_68(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *const i32);
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_69(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_70(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_71(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_72(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_73(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_74(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_75(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *mut CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_76(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *const CxxAllocator<i32>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    stream_: *mut Stream,
    delimiter_: *const libc::c_char,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<Stream>,
        mut delimiter: *const libc::c_char,
    ) {
        let stream = (stream.as_ptr() as *mut Stream);
        (&raw mut (*this).stream_).write((stream));
        (&raw mut (*this).delimiter_).write(delimiter);
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__);
        let value = (value.as_ptr() as *const i32);
        {
            (*(*this).stream_).put((*value));
        };
        if !(((*this).delimiter_).is_null()) {
            {
                (*(*this).stream_).put_str(
                    ::std::ffi::CStr::from_ptr(((*this).delimiter_) as *const libc::c_char)
                        .to_bytes(),
                );
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ostream_iterator_int__char__std_char_traits_char__ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ );
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ );
        let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ );
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ );
        let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ );
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut taken),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ );
        if !(((*this).__node_).is_null()) {
            ({
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_70(LvalueRef::bind(_allocator), _object)
            });
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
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
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_list_node_int_) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_list_link) -> *mut std___cpp2rust_list_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_);
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_14: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_14 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this),
                    _position,
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_),
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        __cpp2rust_delete_71(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ((first) != (last)) {
            ({
                let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link);
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this),
                    position.__link_,
                    _link,
                )
            });
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_node_68(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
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
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_int_) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_int_> for std___cpp2rust_tree_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_tree_link) -> *mut std___cpp2rust_tree_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_tree_node_int_, __base)
            as *mut std___cpp2rust_tree_node_int_)
    }
}
pub unsafe fn __cpp2rust_tree_next_77(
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
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_78(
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
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_79(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_80(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_79(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_81(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_79(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_82(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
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
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_80(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_81(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_81(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_80(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        (*this).__link_ = __cpp2rust_tree_next_77((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_77((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<i32> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const i32  = (( * values ) ).begin() ; let _last: *const i32  = (( * values ) ).end() ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_72 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); __cpp2rust_delete_70 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); if ( { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_73 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_15: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_15 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_83 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_15 ) , ) } ) ) } { 'for_body: { ( { let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_78 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_82 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); { return { temporary!(__tmp_16: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_16, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_16 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : *const i32 , mut last : *const i32 , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); 'loop_: while ( ( first ) != ( last ) ) { ( { let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let args = (args.as_ptr() as *const i32 ); return __cpp2rust_new_node_67 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let args = (args.as_ptr() as *mut i32 ); return __cpp2rust_new_node_69 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_76 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_74 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_75 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: Tag<()> , args: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>, ) { let args = (args.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ); (&raw mut (*this).value).write((Box::leak(Box::new(( * args ) )) as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub value : *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
    pub value: *mut std___cpp2rust_list_iterator_int__false_,
}
impl std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
                value: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ {
    pub _M_payload: std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__,
    pub _M_engaged: bool,
}
impl std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ { _M_payload : <std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ >::default() , _M_engaged : false , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , }
impl std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); return ( * this ) . _M_payload . _M_engaged ;
} pub unsafe fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > { let this = (this.as_ptr() as *const std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); return LvalueRef ::bind ( & mut ( * ( * this ) . _M_payload . _M_payload . value ) ) ;
} pub unsafe fn _M_reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . _M_payload . _M_payload . value = std::ptr::null_mut() ;
( * this ) . _M_payload . _M_engaged = false ;
} }
impl Destructible for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    pub _M_payload: std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__,
}
impl std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_reset(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__);
        {
            let __p = (*this)._M_payload._M_payload.value;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this)._M_payload._M_payload.value = std::ptr::null_mut();
        (*this)._M_payload._M_engaged = false;
    }
}
impl Destructible for std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__);
        {
            let __p = (*this)._M_payload._M_payload.value;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default for std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    fn default() -> Self {
        unsafe {
            std__Optional_base_std___cpp2rust_list_iterator_int__false__ { _M_payload : <std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ >::default() , }
        }
    }
}
pub static mut __is_span_84: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_span_85: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ {
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            unsafe {
                return ((x) * (x));
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> i32>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ {
    _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
            unsafe {
                return ((x) > (1));
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__);
        return true;
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ {
    _M_value: FnPtr<fn(i32) -> f64>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> f64>::new(|mut x: i32| -> f64 {
            unsafe {
                return ((x as f64) + (0.5_f64));
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> f64>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> f64>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> f64>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> f64>>> {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    pub _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        return true;
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> bool>>> {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
impl CopyAssignable for std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        that_: LvalueRef<Const<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__>>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        let that_ = (that_.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        const _: () = assert!(true, "is_nothrow_copy_constructible_v<_Tp>");;
        if (((this).cast_const()) != (that_)) {
            construct_at_86 ( (& mut ( * this ) . _M_value ) , LvalueRef ::bind ( & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * that_ ) ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        that_: RvalueRef<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        let that_ =
            (that_.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__);
        const _: () = assert!(true, "is_nothrow_move_constructible_v<_Tp>");;
        if ((this) != (that_)) {
            construct_at_87 ( (& mut ( * this ) . _M_value ) , RvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * that_ ) ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ {
    _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
            unsafe {
                return (((x) % (2)) == (0));
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__);
        return true;
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ {
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            unsafe {
                return ((x) * (x));
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> i32>> {
        let this =
            (this.as_ptr() as *mut std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
        let this =
            (this.as_ptr() as *const std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
pub unsafe fn operator_eq_88(
    x_: LvalueRef<Const<std_ranges_basic_istream_view_int__char___Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_basic_istream_view_int__char___Iterator);
    return std_ranges_basic_istream_view_int__char___Iterator::_M_at_end(LvalueRef::bind(
        &raw const (*x_),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
struct std_ranges_basic_istream_view_int__char___Iterator {
    _M_parent: *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__,
}
impl std_ranges_basic_istream_view_int__char___Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut parent_: *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__,
    ) {
        (&raw mut (*this)._M_parent).write(parent_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_basic_istream_view_int__char___Iterator>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges_basic_istream_view_int__char___Iterator);
        (&raw mut (*this)._M_parent).write((*_a0)._M_parent);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_basic_istream_view_int__char___Iterator> {
        let this = (this.as_ptr() as *mut std_ranges_basic_istream_view_int__char___Iterator);
        {
            (*(*(*this)._M_parent)._M_stream).extract((&mut (*(*this)._M_parent)._M_object));
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_ranges_basic_istream_view_int__char___Iterator);
        return LvalueRef::bind(&mut (*(*this)._M_parent)._M_object);
    }
    unsafe fn _M_at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_ranges_basic_istream_view_int__char___Iterator);
        return (*(*(*this)._M_parent)._M_stream).is_failed();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_basic_istream_view_int__char__std_char_traits_char__ {
    pub __base:
        std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___,
    _M_stream: *mut Stream,
    _M_object: i32,
}
impl
    Upcast<
        std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___,
    > for std_ranges_basic_istream_view_int__char__std_char_traits_char__
{
    unsafe fn upcast(__p: *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__ ) -> *mut std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___{
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___ )
    }
}
impl Downcast<std_ranges_basic_istream_view_int__char__std_char_traits_char__>
    for std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___,
    ) -> *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__ {
        (derived_ptr!(
            __p,
            std_ranges_basic_istream_view_int__char__std_char_traits_char__,
            __base
        ) as *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__)
    }
}
impl std_ranges_basic_istream_view_int__char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self, stream_: LvalueRef<Stream>) {
        let stream_ = (stream_.as_ptr() as *mut Stream);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___ >::default() );
        (&raw mut (*this)._M_stream).write((stream_));
        (&raw mut (*this)._M_object).write(0_i32);
    }
    pub unsafe fn begin(
        this: LvalueRef<Self>,
    ) -> std_ranges_basic_istream_view_int__char___Iterator {
        let this =
            (this.as_ptr() as *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__);
        {
            (*(*this)._M_stream).extract((&mut (*this)._M_object));
        };
        return {
            let mut __v: std_ranges_basic_istream_view_int__char___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_basic_istream_view_int__char___Iterator::constructor_1(&raw mut __v, this);
            __v
        };
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = (this.as_ptr()
            as *const std_ranges_basic_istream_view_int__char__std_char_traits_char__);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0));
    }
}
pub unsafe fn operator_eq_89(
    x_: LvalueRef<Const<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let x_ = (x_.as_ptr()
        as *const std_ranges_basic_istream_view_std_basic_string_char___char___Iterator);
    return std_ranges_basic_istream_view_std_basic_string_char___char___Iterator::_M_at_end(
        LvalueRef::bind(&raw const (*x_)),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
struct std_ranges_basic_istream_view_std_basic_string_char___char___Iterator { _M_parent : *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ , }
impl std_ranges_basic_istream_view_std_basic_string_char___char___Iterator {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut parent_: *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__,
    ) {
        (&raw mut (*this)._M_parent).write(parent_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_ranges_basic_istream_view_std_basic_string_char___char___Iterator);
        (&raw mut (*this)._M_parent).write((*_a0)._M_parent);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator> {
        let this = (this.as_ptr()
            as *mut std_ranges_basic_istream_view_std_basic_string_char___char___Iterator);
        {
            (*(*(*this)._M_parent)._M_stream).extract_string((&mut (*(*this)._M_parent)._M_object));
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *const std_ranges_basic_istream_view_std_basic_string_char___char___Iterator);
        return LvalueRef::bind(&mut (*(*this)._M_parent)._M_object);
    }
    unsafe fn _M_at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_ranges_basic_istream_view_std_basic_string_char___char___Iterator);
        return (*(*(*this)._M_parent)._M_stream).is_failed();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { pub __base : std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ , _M_stream : *mut Stream , _M_object : Vec<libc::c_char> , }
impl Upcast<std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___> for std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { unsafe fn upcast(__p: *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ) -> *mut std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ ) } }
impl Downcast<std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__> for std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ ) -> *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__  { (derived_ptr!(__p, std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__, __base) as *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ) } }
impl std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { pub unsafe fn constructor_1(this: *mut Self, stream_: LvalueRef<Stream >, ) { let stream_ = (stream_.as_ptr() as *mut Stream ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ >::default() ); (&raw mut (*this)._M_stream).write((stream_ ) ); (&raw mut (*this)._M_object).write(vec![0] ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_basic_istream_view_std_basic_string_char___char___Iterator { let this = (this.as_ptr() as *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ); {(( * ( * this ) . _M_stream ) ).extract_string((&mut ( * this ) . _M_object ));} ;
return { let mut __v: std_ranges_basic_istream_view_std_basic_string_char___char___Iterator  = ZeroInitialization::zero_init(); std_ranges_basic_istream_view_std_basic_string_char___char___Iterator::constructor_1(&raw mut __v, this ) ;
__v } ;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , ) -> std_default_sentinel_t { let this = (this.as_ptr() as *const std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ); return (*std::cell::LazyCell::force_mut(&mut *&raw mut default_sentinel_0)) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_stream).write(( * _a0 ) . _M_stream ); (&raw mut (*this)._M_object).write(std::mem::replace((&mut ( * _a0 ) . _M_object ), vec![0]) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    __empty: u8,
}
impl std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call_1_char_struct_std_char_traits_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__,
        e_: LvalueRef<Stream>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        let e_ = (e_.as_ptr() as *mut Stream);
        std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::constructor_1(__return, LvalueRef::bind(e_ )) ;
        return;
    }
}
pub static mut istream_90: std::cell::LazyCell<
    std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___,
> = std::cell::LazyCell::new(|| unsafe {
    <std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default()
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int______0_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3_____0_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char______0_
{
    __empty: u8,
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ , pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { pub unsafe fn operator_call_2_class_std_set_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_set_int__std_less_int___std_allocator_int__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ ); let r_ = (r_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__ ); return { temporary!(__tmp_17: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_set_int__ref_const_class__lambda_at_ranges_views_cpp_26_34__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_17 = <std_ranges_views__Transform >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ , pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34__ ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ , r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ ); let r_ = (r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ); { temporary!(__tmp_18: std_ranges_views__Filter = ZeroInitialization::zero_init());std_ranges_views__Filter :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___const_class__lambda_at_ranges_views_cpp_27_31__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_18 = <std_ranges_views__Filter >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = (arg_.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ >::default() );
        (&raw mut (*this)._M_arg).write((*arg_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ , pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {
    pub unsafe fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<[i32; 3]>,
    ) -> std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_);
        let r_ = (r_.as_ptr() as *mut [i32; 3]);
        return {
            temporary!(__tmp_19: std_ranges_views__Drop = ZeroInitialization::zero_init());
            std_ranges_views__Drop::operator_call_1_struct_std_array_int__3__ref_long(
                LvalueRef::bind(&(*(temporary!(__tmp_19 = <std_ranges_views__Drop>::default())))),
                LvalueRef::bind(r_),
                ((*this)._M_arg as i64),
            )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = (arg_.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >::default() );
        (&raw mut (*this)._M_arg).write((*arg_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ , pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        r_: *mut [i32; 3],
    ) -> std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_);
        return {
            temporary!(__tmp_20: std_ranges_views__Take = ZeroInitialization::zero_init());
            std_ranges_views__Take::operator_call_1_int__ref_arr3arr_long(
                LvalueRef::bind(&(*(temporary!(__tmp_20 = <std_ranges_views__Take>::default())))),
                r_,
                ((*this)._M_arg as i64),
            )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> f64 > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> f64 > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ , pub _M_arg : FnPtr<fn(i32 ,) -> f64 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); return { temporary!(__tmp_21: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_41_30__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_21 = <std_ranges_views__Transform >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ , pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ , r_: LvalueRef<CxxVector<i32> >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); { temporary!(__tmp_22: std_ranges_views__Filter = ZeroInitialization::zero_init());std_ranges_views__Filter :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_61_29__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_22 = <std_ranges_views__Filter >::default() ) ) ) ) , __return , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .copy_from() ); } }
pub static mut _S_has_simple_call_op_97: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ , pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ , r_: LvalueRef<CxxVector<i32> >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); { temporary!(__tmp_23: std_ranges_views__Filter = ZeroInitialization::zero_init());std_ranges_views__Filter :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_64_15__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = <std_ranges_views__Filter >::default() ) ) ) ) , __return , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .copy_from() ); } }
pub static mut _S_has_simple_call_op_98: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ , pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15__ ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ , r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ ); let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ); { temporary!(__tmp_24: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___const_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_24 = <std_ranges_views__Transform >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} pub unsafe fn operator_call_2_class_std_vector_int_ ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ , r_: RvalueRef<CxxVector<i32> >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); { temporary!(__tmp_25: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_vector_int__const_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_25 = <std_ranges_views__Transform >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { pub unsafe fn constructor_1_1(this: *mut Self, lhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ >, rhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >, ) { let lhs_ = (lhs_.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ ); let rhs_ = (rhs_.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ >::default() ); (&raw mut (*this)._M_lhs).write(( * lhs_ ) .clone() ); (&raw mut (*this)._M_rhs).write(( * rhs_ ) .clone() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ , pub _M_lhs : std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ , pub _M_rhs : std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____> for std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ ) } }
impl Downcast<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ ) -> *mut std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___  { (derived_ptr!(__p, std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___, __base) as *mut std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ ) } }
impl std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ , r_: LvalueRef<CxxVector<i32> >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); { temporary!(__tmp_26: std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ = ZeroInitialization::zero_init());( { temporary!(__tmp_26, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * this ) . _M_lhs ) , &raw mut __tmp_26 , LvalueRef ::bind ( r_ ) , ) ); std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15__ ( LvalueRef::bind(&raw const ( * this ) . _M_rhs ) , __return , RvalueRef ::bind ( & mut __tmp_26 ) , ) } ) } ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____
{
    __empty: u8,
}pub unsafe fn operator_bitor_100 ( r_: LvalueRef<std_set_int__std_less_int___std_allocator_int__ >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__{
    let r_ = (r_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ );
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ :: operator_call_2_class_std_set_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_101(
    __return: *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ >,
) {
    let r_ = (r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ );
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ );
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34__ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_102(
    r_: LvalueRef<std_list_int__std_allocator_int__>,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) -> std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    let r_ = (r_.as_ptr() as *mut std_list_int__std_allocator_int__);
    let self__ = (self__.as_ptr() as *const std_ranges_views__Reverse);
    return std_ranges_views__Reverse::operator_call_1_class_std_list_int__ref(
        LvalueRef::bind(&raw const (*self__)),
        LvalueRef::bind(r_),
    );
}
pub unsafe fn operator_bitor_103(
    r_: LvalueRef<[i32; 3]>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_>,
) -> std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
    let r_ = (r_.as_ptr() as *mut [i32; 3]);
    let self__ =
        (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_);
    return std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ :: operator_call_2_struct_std_array_int__3__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_104(
    r_: *mut [i32; 3],
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) -> std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
    let self__ =
        (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_);
    return std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_int__ref_arr3arr ( LvalueRef::bind(&raw const ( * self__ ) ) , r_ , ) ;
}pub unsafe fn operator_bitor_105 ( r_: LvalueRef<Vec<libc::c_char> >, self__: LvalueRef<Const<std_ranges_views__Reverse >>, ) -> std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let r_ = (r_.as_ptr() as *mut Vec<libc::c_char>);
    let self__ = (self__.as_ptr() as *const std_ranges_views__Reverse);
    return std_ranges_views__Reverse::operator_call_1_class_std_basic_string_char__ref(
        LvalueRef::bind(&raw const (*self__)),
        LvalueRef::bind(r_),
    );
}pub unsafe fn operator_bitor_106 ( r_: LvalueRef<CxxVector<i32> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__{
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ );
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_107(
    __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__,
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ >,
) {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ );
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_108(
    __return: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__,
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ >,
) {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ );
    std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_109(
    __return: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__,
    r_: RvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >,
) {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ );
    std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ :: operator_call_2_class_std_vector_int_ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}pub unsafe fn operator_bitor_110 ( lhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ >, rhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >, ) -> std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___{
    let lhs_ = (lhs_.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ );
    let rhs_ = (rhs_.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ );
    return {
        let mut __v: std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___  = ZeroInitialization::zero_init();
        std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___::constructor_1_1(&raw mut __v, RvalueRef::bind(lhs_ ), RvalueRef::bind(rhs_ )) ;
        __v
    };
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
    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cpp_27_31_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cpp_61_29_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cpp_64_15__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__::constructor_1_1(&raw mut __v, 0 , LvalueRef::bind(args_ )) ;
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
    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cpp_26_34_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cpp_41_30_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> f64 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> f64>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cpp_65_13__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__::constructor_1_1(&raw mut __v, 0 , LvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_);
        let args_ = (args_.as_ptr() as *mut i32);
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
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_);
        let args_ = (args_.as_ptr() as *mut i32);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { }
impl std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { }
impl std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let t_ = (t_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ { pub __base : std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ , _M_r : *mut std_set_int__std_less_int___std_allocator_int__ , }
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____> for std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ { unsafe fn upcast(__p: *mut std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ ) } }
impl Downcast<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___> for std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ ) -> *mut std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___  { (derived_ptr!(__p, std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___, __base) as *mut std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ ) } }
impl std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *const std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___);
        return std_ranges___access__Begin::operator_call_2_class_std_set_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr()
            as *const std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___);
        return std_ranges___access__End::operator_call_2_class_std_set_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
}
impl std_ranges_ref_view_std_list_int__std_allocator_int___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        t_: LvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let t_ = (t_.as_ptr() as *mut std_list_int__std_allocator_int__);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_list_int__std_allocator_int___ {
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____,
    _M_r: *mut std_list_int__std_allocator_int__,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____>
    for std_ranges_ref_view_std_list_int__std_allocator_int___
{
    unsafe fn upcast(
        __p: *mut std_ranges_ref_view_std_list_int__std_allocator_int___,
    ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____
    {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____ )
    }
}
impl Downcast<std_ranges_ref_view_std_list_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____,
    ) -> *mut std_ranges_ref_view_std_list_int__std_allocator_int___ {
        (derived_ptr!(
            __p,
            std_ranges_ref_view_std_list_int__std_allocator_int___,
            __base
        ) as *mut std_ranges_ref_view_std_list_int__std_allocator_int___)
    }
}
impl std_ranges_ref_view_std_list_int__std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_list_int__std_allocator_int___);
        return std_ranges___access__Begin::operator_call_2_class_std_list_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_list_int__std_allocator_int___);
        return std_ranges___access__End::operator_call_2_class_std_list_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
}
impl std_ranges_ref_view_std_array_int__3__ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<[i32; 3]>) {
        let t_ = (t_.as_ptr() as *mut [i32; 3]);
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___>::default());
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_array_int__3__ {
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___,
    _M_r: *mut [i32; 3],
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___>
    for std_ranges_ref_view_std_array_int__3__
{
    unsafe fn upcast(
        __p: *mut std_ranges_ref_view_std_array_int__3__,
    ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___)
    }
}
impl Downcast<std_ranges_ref_view_std_array_int__3__>
    for std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___,
    ) -> *mut std_ranges_ref_view_std_array_int__3__ {
        (derived_ptr!(__p, std_ranges_ref_view_std_array_int__3__, __base)
            as *mut std_ranges_ref_view_std_array_int__3__)
    }
}
impl std_ranges_ref_view_std_array_int__3__ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_array_int__3__);
        return std_ranges___access__Begin::operator_call_2_struct_std_array_int__3__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_array_int__3__);
        return std_ranges___access__End::operator_call_2_struct_std_array_int__3__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_array_int__3__);
        return std_ranges___access__Size::operator_call_2_struct_std_array_int__3__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_16))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
}
impl std_ranges_ref_view_intarr3arr_ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: *mut [i32; 3]) {
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_ranges_ref_view_intarr3arr__>::default());
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_intarr3arr_ {
    pub __base: std_ranges_view_interface_std_ranges_ref_view_intarr3arr__,
    _M_r: *mut [i32; 3],
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_intarr3arr__>
    for std_ranges_ref_view_intarr3arr_
{
    unsafe fn upcast(
        __p: *mut std_ranges_ref_view_intarr3arr_,
    ) -> *mut std_ranges_view_interface_std_ranges_ref_view_intarr3arr__ {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_intarr3arr__)
    }
}
impl Downcast<std_ranges_ref_view_intarr3arr_>
    for std_ranges_view_interface_std_ranges_ref_view_intarr3arr__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_intarr3arr__,
    ) -> *mut std_ranges_ref_view_intarr3arr_ {
        (derived_ptr!(__p, std_ranges_ref_view_intarr3arr_, __base)
            as *mut std_ranges_ref_view_intarr3arr_)
    }
}
impl std_ranges_ref_view_intarr3arr_ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges_ref_view_intarr3arr_);
        return std_ranges___access__Begin::operator_call_2_int__ref_arr3arr(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            &mut (*(*this)._M_r),
        );
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges_ref_view_intarr3arr_);
        return std_ranges___access__End::operator_call_2_int__ref_arr3arr(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            &mut (*(*this)._M_r),
        );
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_ranges_ref_view_intarr3arr_);
        return std_ranges___access__Size::operator_call_2_int__ref_arr3arr(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_16))),
            &mut (*(*this)._M_r),
        );
    }
}
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<Vec<libc::c_char>>) {
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , _M_r : *mut Vec<libc::c_char> , }
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { unsafe fn upcast(__p: *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl Downcast<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  { (derived_ptr!(__p, std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } }
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    _M_r: *mut CxxVector<i32>,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____>
    for std_ranges_ref_view_std_vector_int__std_allocator_int___
{
    unsafe fn upcast(
        __p: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____
    {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ )
    }
}
impl Downcast<std_ranges_ref_view_std_vector_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    ) -> *mut std_ranges_ref_view_std_vector_int__std_allocator_int___ {
        (derived_ptr!(
            __p,
            std_ranges_ref_view_std_vector_int__std_allocator_int___,
            __base
        ) as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___)
    }
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_ranges_owning_view_std_vector_int__std_allocator_int___ {
    pub __base:
        std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____,
    _M_r: CxxVector<i32>,
}
impl Upcast<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____>
    for std_ranges_owning_view_std_vector_int__std_allocator_int___
{
    unsafe fn upcast(
        __p: *mut std_ranges_owning_view_std_vector_int__std_allocator_int___,
    ) -> *mut std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____
    {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ )
    }
}
impl Downcast<std_ranges_owning_view_std_vector_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____,
    ) -> *mut std_ranges_owning_view_std_vector_int__std_allocator_int___ {
        (derived_ptr!(
            __p,
            std_ranges_owning_view_std_vector_int__std_allocator_int___,
            __base
        ) as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___)
    }
}
impl std_ranges_owning_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ >::default() );
        Constructor::construct((&raw mut (*this)._M_r), ());
    }
    pub unsafe fn constructor_2(this: *mut Self, t_: RvalueRef<CxxVector<i32>>) {
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ >::default() );
        Constructor::construct((&raw mut (*this)._M_r), ((t_).bind_rvalue(),));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct((&raw mut (*this)._M_r), ((&mut (*_a0)._M_r).bind_rvalue(),));
    }
    pub unsafe fn begin_9(this: LvalueRef<Self>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            __return,
            LvalueRef::bind(&mut (*this)._M_r),
        );
        return;
    }
    pub unsafe fn end_10(this: LvalueRef<Self>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            __return,
            LvalueRef::bind(&mut (*this)._M_r),
        );
        return;
    }
    pub unsafe fn begin_11(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *const std_ranges_owning_view_std_vector_int__std_allocator_int___);
        std_ranges___access__Begin::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14))),
            __return,
            LvalueRef::bind(&(*this)._M_r),
        );
        return;
    }
    pub unsafe fn end_12(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *const std_ranges_owning_view_std_vector_int__std_allocator_int___);
        std_ranges___access__End::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15))),
            __return,
            LvalueRef::bind(&(*this)._M_r),
        );
        return;
    }
    pub unsafe fn size_15(this: LvalueRef<Self>) -> usize {
        let this =
            (this.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___);
        return std_ranges___access__Size::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_16))),
            LvalueRef::bind(&mut (*this)._M_r),
        );
    }
    pub unsafe fn size_16(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            (this.as_ptr() as *const std_ranges_owning_view_std_vector_int__std_allocator_int___);
        return std_ranges___access__Size::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_16))),
            LvalueRef::bind(&(*this)._M_r),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub __base : std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , }
impl Upcast<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn upcast(__p: *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) -> *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__  { (base_ptr!(__p, __base) as *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) } }
impl Downcast<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn downcast(__p: *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) -> *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__  { (derived_ptr!(__p, std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__, __base) as *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) } }
impl std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >, ) { let other_ = (other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() ); std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} pub unsafe fn operator_deref_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >> { let this = (this.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); return LvalueRef ::bind ( ((std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ) ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > { let this = (this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); let other_ = (other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); if ( ( (other_ ) ) != ( ( this ) .cast_const() ) ) { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > { let this = (this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); let other_ = (other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ); std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { __base : <std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ {
    pub __base: std__Optional_base_std___cpp2rust_list_iterator_int__false__,
}
impl Upcast<std__Optional_base_std___cpp2rust_list_iterator_int__false__>
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    unsafe fn upcast(
        __p: *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
    ) -> *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
        (base_ptr!(__p, __base)
            as *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__)
    }
}
impl Downcast<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>
    for std__Optional_base_std___cpp2rust_list_iterator_int__false__
{
    unsafe fn downcast(
        __p: *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__,
    ) -> *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
    {
        (derived_ptr!(__p, std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__, __base) as *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ )
    }
}
impl std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ );
        (&raw mut (*this).__base)
            .write(<std__Optional_base_std___cpp2rust_list_iterator_int__false__>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other_: RvalueRef<
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
        >,
    ) {
        let other_ = (other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ );
        (&raw mut (*this).__base)
            .write(<std__Optional_base_std___cpp2rust_list_iterator_int__false__>::default());
        std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(LvalueRef::bind(
            &raw mut (*other_).__base,
        ));
    }
}
impl CopyAssignable
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ >>,
    ) -> LvalueRef<
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
    > {
        let this = (this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ );
        let other_ = (other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ );
        if ((other_) != ((this).cast_const())) {
            std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other_: RvalueRef<
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
        >,
    ) -> LvalueRef<
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
    > {
        let this = (this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ );
        let other_ = (other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ );
        std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(LvalueRef::bind(
            &raw mut (*this).__base,
        ));
        std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(LvalueRef::bind(
            &raw mut (*other_).__base,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    fn default() -> Self {
        unsafe {
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ {
                __base: <std__Optional_base_std___cpp2rust_list_iterator_int__false__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { pub __base : std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , }
impl Upcast<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { unsafe fn upcast(__p: *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) -> *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__  { (base_ptr!(__p, __base) as *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) } }
impl Downcast<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn downcast(__p: *mut std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) -> *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___  { (derived_ptr!(__p, std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___, __base) as *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) } }
impl Upcast<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { unsafe fn upcast(__p: *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) -> *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__  { (base_ptr!(__p, __base.__base) as *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) } }
impl Downcast<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { unsafe fn downcast(__p: *mut std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ ) -> *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___  { (derived_ptr!(__p, std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___, __base.__base) as *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) } }
impl std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { pub unsafe fn _M_has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ); return std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_is_engaged ( LvalueRef::bind(&raw const ( * this ) . __base . __base ) , ) ;
} pub unsafe fn _M_get ( this: LvalueRef<Const<Self>> , _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ); let _a0 = (_a0.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return ( * ((std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ :: operator_deref_9 ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ) ) ;
} pub unsafe fn _M_set ( this: LvalueRef<Self> , _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >>, it_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>, ) { let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ); let _a0 = (_a0.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ); let it_ = (it_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } construct_at_111 ( (& mut ( * this ) . __base . __base . _M_payload . _M_payload ) , LvalueRef ::bind ( & Tag::new() ) , LvalueRef ::bind ( it_ ) , ) ;
( * this ) . __base . __base . _M_payload . _M_engaged = true ;
} pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ); std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ); std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::constructor_3(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { __base : <std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    pub __base:
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
}
impl Upcast<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    unsafe fn upcast(
        __p: *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    ) -> *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
    {
        (base_ptr!(__p, __base) as *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ )
    }
}
impl
    Downcast<
        std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    > for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    unsafe fn downcast(__p: *mut std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ ) -> *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____{
        (derived_ptr!(__p, std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____, __base) as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ )
    }
}
impl Upcast<std__Optional_base_std___cpp2rust_list_iterator_int__false__>
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    unsafe fn upcast(
        __p: *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    ) -> *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
        (base_ptr!(__p, __base.__base)
            as *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__)
    }
}
impl
    Downcast<
        std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    > for std__Optional_base_std___cpp2rust_list_iterator_int__false__
{
    unsafe fn downcast(__p: *mut std__Optional_base_std___cpp2rust_list_iterator_int__false__ ) -> *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____{
        (derived_ptr!(__p, std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____, __base.__base) as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ )
    }
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ );
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ );
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__::constructor_3(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    fn default() -> Self {
        unsafe {
            std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ { __base : <std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
    _M_offset: isize,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
                _M_offset: (-1_i32 as isize),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >,
    ) {
        let other_ = (other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        (&raw mut (*this)._M_offset).write((-1_i32 as i64));
        assign!((*this) = RvalueRef((*other_)));
    }
    pub unsafe fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        return (((*this)._M_offset) >= (0_i64));
    }
    pub unsafe fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        let r_ = (r_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            Addition::addition((__return), (temporary!(__tmp_27, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_27 , LvalueRef ::bind ( r_ ) , ) )).bind_lvalue_const(), (&(( ( * this ) . _M_offset as isize ) )).bind_lvalue_const())
        };
        return;
    }
    pub unsafe fn _M_set(
        this: LvalueRef<Self>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
        it_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) {
        let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        let r_ = (r_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        let it_ = (it_.as_ptr() as *const RandomAccessIterator<i32>);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ( * this ) . _M_offset = ( ( match ((temporary!(__tmp_29, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_29 , LvalueRef ::bind ( r_ ) , ) ) as *const RandomAccessIterator<i32> ),) { (tmp_28_,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (it_ ).bind_lvalue_const(), (tmp_28_ ).bind_lvalue_const()); __r} } } ) as i64 )
        };
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ > { let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ ); let other_ = (other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ ); ( * this ) . _M_offset = ( * other_ ) . _M_offset ;
( * other_ ) . _M_offset = ( - 1_i32 as i64 ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___
{
    __empty: u8,
}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
{ { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    __empty: u8,
}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
{ return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn operator_eq_112(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator );
    let y_ = (y_.as_ptr() as *const std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator );
    return ({
        let _x_: *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = & ( * x_ ) . _M_current ;
        let _y_: *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = & ( * y_ ) . _M_current ;
        operator_eq_65(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ , _M_current : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , _M_parent : *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator ) -> *mut std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___  { (base_ptr!(__p, __base) as *mut std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { unsafe fn downcast(__p: *mut std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) -> *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator, __base) as *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator ) } }
impl std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ , mut current_: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , ) { (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() ); (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator ); return std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator ); MoveAssignable::move_assign((& mut ( * this ) . _M_current ).bind_lvalue(), (& mut (( { let _first_: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = ( * ((std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ).as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ) ) ; let _last_: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ; let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_113 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_27_31__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_66)) ) , _first_ , _last_ , _pred_ , <std_identity >::default() , ) } ) )).bind_rvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { fn default() -> Self { unsafe { std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { __base : <std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() , _M_current : <std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >::default() , _M_parent : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ { pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ , pub _M_base : std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___> for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ ) -> *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ ) -> *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__, __base) as *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ ) } }
impl std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , mut pred_: FnPtr<fn(i32 ,) -> bool > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ >::default() ); (&raw mut (*this)._M_base).write(base_ .clone() ); std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__::constructor_3(&raw mut (*this)._M_pred, RvalueRef::bind(& mut pred_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ ); if std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::_M_has_value ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) { return { let mut __v: std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator::constructor_2(&raw mut __v, this , ( { let _arg0: *const std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__  = & ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::_M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _arg0 ) , ) } ) ) ;
__v } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } let mut it_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ = ( { let _first_: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ; let _last_: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ; let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_113 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_27_31__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_66)) ) , _first_ , _last_ , _pred_ , <std_identity >::default() , ) } ) ;
;
;
( { let _arg0: *const std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__  = & ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::_M_set ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _arg0 ) , LvalueRef ::bind ( & it_ ) , ) } ) ;
return { let mut __v: std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator::constructor_2(&raw mut __v, this , it_ ) ;
__v } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ ); { return { let mut __v: std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base .clone() ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::constructor_2(&raw mut (*this)._M_cached_begin, LvalueRef::bind(& ( * _a0 ) . _M_cached_begin )) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base .clone() ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub unsafe fn operator_eq_19(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator );
    let y_ = (y_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator );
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
struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ , _M_current : RandomAccessIterator<i32> , _M_parent : *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator ) -> *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (base_ptr!(__p, __base) as *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn downcast(__p: *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator ) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator ); { temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut ( * this ) . _M_current ).bind_lvalue(), (temporary!(__tmp_30, ( { temporary!(__tmp_31, Constructor::construct((&raw mut __tmp_31), ((PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ).bind_rvalue(),)) ); temporary!(__tmp_32, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_32 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_114 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_61_29__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_66)) ) , &raw mut __tmp_30 , ParameterObject::bind(& mut __tmp_31) , ParameterObject::bind(& mut __tmp_32) , _pred_ , <std_identity >::default() , ) } ) )).bind_rvalue()).as_ptr() } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ { pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ) -> *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ ) -> *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut pred_: FnPtr<fn(i32 ,) -> bool > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__::constructor_3(&raw mut (*this)._M_pred, RvalueRef::bind(& mut pred_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ); if std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) { { temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_33, ( { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , &raw mut __tmp_33 , LvalueRef ::bind ( _r_ ) , ) } ) )) ) ;
__v } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_, (RandomAccessIterator<i32> ), |it_| { temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_34, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_34 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); temporary!(__tmp_35, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_35 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_114 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_61_29__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_66)) ) , it_ , ParameterObject::bind(& mut __tmp_34) , ParameterObject::bind(& mut __tmp_35) , _pred_ , <std_identity >::default() , ) } )  }); ;
;
( { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & it_ ) , ) } ) ;
{ temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_36, Constructor::construct((&raw mut __tmp_36), ((& mut it_ ).bind_rvalue(),)) )) ) ;
__v } } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ); { { temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_37, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_37 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub unsafe fn operator_eq_115(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator );
    let y_ = (y_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator );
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
struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ , _M_current : RandomAccessIterator<i32> , _M_parent : *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator ) -> *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (base_ptr!(__p, __base) as *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn downcast(__p: *mut std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator ) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator > { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator ); { temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut ( * this ) . _M_current ).bind_lvalue(), (temporary!(__tmp_38, ( { temporary!(__tmp_39, Constructor::construct((&raw mut __tmp_39), ((PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ).bind_rvalue(),)) ); temporary!(__tmp_40, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_40 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) ); let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_116 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_64_15__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_66)) ) , &raw mut __tmp_38 , ParameterObject::bind(& mut __tmp_39) , ParameterObject::bind(& mut __tmp_40) , _pred_ , <std_identity >::default() , ) } ) )).bind_rvalue()).as_ptr() } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ { pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ { unsafe fn upcast(__p: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ) -> *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ ) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ ) -> *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__  { (derived_ptr!(__p, std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__, __base) as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut pred_: FnPtr<fn(i32 ,) -> bool > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__::constructor_3(&raw mut (*this)._M_pred, RvalueRef::bind(& mut pred_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ); if std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) { { temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_41, ( { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , &raw mut __tmp_41 , LvalueRef ::bind ( _r_ ) , ) } ) )) ) ;
__v } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_, (RandomAccessIterator<i32> ), |it_| { temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_43: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_42, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_42 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); temporary!(__tmp_43, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_43 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_116 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_64_15__ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_66)) ) , it_ , ParameterObject::bind(& mut __tmp_42) , ParameterObject::bind(& mut __tmp_43) , _pred_ , <std_identity >::default() , ) } )  }); ;
;
( { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & it_ ) , ) } ) ;
{ temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_44, Constructor::construct((&raw mut __tmp_44), ((& mut it_ ).bind_rvalue(),)) )) ) ;
__v } } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { let this = (this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ); { { temporary!(__tmp_45: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_45, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_45 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub static mut _S_arity_117: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_118: std::cell::LazyCell<bool> =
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
    pub unsafe fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___const_class__lambda_at_ranges_views_cpp_27_31__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Filter);
        let r_ = (r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ );
        let p_ = (p_.as_ptr() as *const FnPtr<fn(i32) -> bool>);
        std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__::constructor_2(__return, ( * r_ ) .clone() , ( * p_ ) .copy_from() ) ;
        return;
    }
    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_61_29__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__,
        r_: LvalueRef<CxxVector<i32>>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Filter);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let p_ = (p_.as_ptr() as *const FnPtr<fn(i32) -> bool>);
        std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__::constructor_2(__return, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * p_ ) .copy_from() ) ;
        return;
    }
    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_64_15__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__,
        r_: LvalueRef<CxxVector<i32>>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Filter);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let p_ = (p_.as_ptr() as *const FnPtr<fn(i32) -> bool>);
        std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_2(__return, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * p_ ) .copy_from() ) ;
        return;
    }
}
pub static mut filter_119: std::cell::LazyCell<std_ranges_views__Filter> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Filter>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_
{
    _M_end: std___cpp2rust_tree_iterator_int__true_,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_ { _M_end : <std___cpp2rust_tree_iterator_int__true_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_
{
    _M_end: std___cpp2rust_tree_iterator_int__true_,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_ { _M_end : <std___cpp2rust_tree_iterator_int__true_ >::default() , } } } }
pub unsafe fn operator_eq_65(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ );
    return ({
        let _a: *const std___cpp2rust_tree_iterator_int__true_ = &(*x_)._M_current;
        let _b: *const std___cpp2rust_tree_iterator_int__true_ = &(*y_)._M_current;
        operator_eq_83(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn iter_move_120(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>,
) -> i32 {
    let i_ = (i_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ );
    {
        return std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { pub __base : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ , _M_current : std___cpp2rust_tree_iterator_int__true_ , _M_parent : *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , mut current_: std___cpp2rust_tree_iterator_int__true_ , ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ >::default() ); (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ); return ( { let _f: *mut FnPtr<fn(i32 ,) -> i32 >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *const i32  = & ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *const i32 ) ) ; __invoke_41 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ); std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ ); let mut tmp_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ = ( * this ) ;
;
;
std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
return tmp_ ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { __base : <std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ >::default() , _M_current : <std___cpp2rust_tree_iterator_int__true_ >::default() , _M_parent : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { pub __base : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ , _M_current : std___cpp2rust_tree_iterator_int__true_ , _M_parent : *const std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ ); return ( { let _f: *const FnPtr<fn(i32 ,) -> i32 >  = & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *const i32  = & ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *const i32 ) ) ; __invoke_56 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { __base : <std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ >::default() , _M_current : <std___cpp2rust_tree_iterator_int__true_ >::default() , _M_parent : std::ptr::null() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ , pub _M_base : std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ , _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ) -> *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ , mut fun_: FnPtr<fn(i32 ,) -> i32 > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ); return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ ); return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_false_
{
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_true_
{
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
pub unsafe fn operator_eq_121(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ );
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_122(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ );
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_123(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ , _M_current : RandomAccessIterator<i32> , _M_parent : *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> f64 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ ); return ( { let _f: *mut FnPtr<fn(i32 ,) -> f64 >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> f64 > ) ) ; let _args: *mut i32  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_46 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ ); PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ ); let mut tmp_ : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ = ( * this ) .clone() ;
;
;
std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
return tmp_ .clone() ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type DifferenceType = i64 ; type ValueType = f64 ; type Pointer = () ; type Reference = f64 ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_cmp_124(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ );
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_123(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ , _M_current : RandomAccessIterator<i32> , _M_parent : *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null() ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> f64 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ ); return ( { let _f: *const FnPtr<fn(i32 ,) -> f64 >  = & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> f64 > ) ) ; let _args: *mut i32  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_57 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { type DifferenceType = i64 ; type ValueType = f64 ; type Pointer = () ; type Reference = f64 ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ ) -> *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ ) -> *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__, __base) as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ ) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut fun_: FnPtr<fn(i32 ,) -> f64 > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ ); { temporary!(__tmp_46: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_46, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_46 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ ); { temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_47, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_47 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_ { _M_end : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator , }
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_1(&raw mut (*this)._M_end) ;
} }
pub unsafe fn operator_eq_125(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    return ({
        let _x_: *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator  = & ( * x_ ) . _M_current ;
        let _y_: *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator  = & ( * y_ ) . _M_current ;
        operator_eq_115(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { pub __base : std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ , _M_current : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator , _M_parent : *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_> for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ) -> *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_> for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ ) -> *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_, __base) as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ) } }
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_1(&raw mut (*this)._M_current) ;
(&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ , mut current_: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator , ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); (&raw mut (*this)._M_current).write(current_ .clone() ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ); return ( { let _f: *mut FnPtr<fn(i32 ,) -> i32 >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *mut i32  = & mut ( * ((std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *mut i32 ) ) ; __invoke_54 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ { pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ , pub _M_base : std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ , _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___> for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ ) -> *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ ) -> *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__, __base) as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ ) } }
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ { pub unsafe fn constructor_2(this: *mut Self, base_: ParameterObject<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, mut fun_: FnPtr<fn(i32 ,) -> i32 > , ) { let base_ = (base_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ >::default() ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(base_ )) ;
std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ ); return { let mut __v: std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ ); return { let mut __v: std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_fun).write(( * _a0 ) . _M_fun .clone() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_
{
    __empty: u8,
}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_
{
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_true_
{
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
pub unsafe fn operator_eq_126(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_127(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_123(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn iter_move_128(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> i32 {
    let i_ = (i_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ );
    {
        return std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { pub __base : std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ , _M_current : RandomAccessIterator<i32> , _M_parent : *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ) -> *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ ) -> *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_, __base) as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ) } }
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ); return ( { let _f: *mut FnPtr<fn(i32 ,) -> i32 >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *mut i32  = & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_54 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ); PrefixIncrement::prefix_increment((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut n_ : i64 , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ ); return ( { let _f: *mut FnPtr<fn(i32 ,) -> i32 >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *mut i32  = & mut ( * Subscripting::subscripting((& ( * this ) . _M_current ).bind_lvalue_const(), (&(( n_ as isize ) )).bind_lvalue_const()).as_ptr() ) ; __invoke_54 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_cmp_129(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ );
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_130(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn iter_move_131(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >>,
) -> i32 {
    let i_ = (i_.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ );
    {
        return std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { pub __base : std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ , _M_current : RandomAccessIterator<i32> , _M_parent : *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ ) -> *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_  { (base_ptr!(__p, __base) as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ { unsafe fn downcast(__p: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ ) -> *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_, __base) as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ ) } }
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ >::default() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ >::default() ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ ); return ( { let _f: *const FnPtr<fn(i32 ,) -> i32 >  = & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *const i32  = & ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *const i32 ) ) ; __invoke_55 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut n_ : i64 , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ ); return ( { let _f: *const FnPtr<fn(i32 ,) -> i32 >  = & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,) -> i32 > ) ) ; let _args: *const i32  = & ( * Subscripting::subscripting((& ( * this ) . _M_current ).bind_lvalue_const(), (&(( n_ as isize ) )).bind_lvalue_const()).as_ptr() ) ; __invoke_55 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ { pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ , _M_base : std_ranges_owning_view_std_vector_int__std_allocator_int___ , _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ { unsafe fn upcast(__p: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ) -> *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ ) } }
impl Downcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ ) -> *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__  { (derived_ptr!(__p, std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__, __base) as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ) } }
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ >::default() ); std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_1(&raw mut (*this)._M_base) ;
std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__::constructor_1(&raw mut (*this)._M_fun) ;
} pub unsafe fn constructor_2(this: *mut Self, base_: ParameterObject<std_ranges_owning_view_std_vector_int__std_allocator_int___ >, mut fun_: FnPtr<fn(i32 ,) -> i32 > , ) { let base_ = (base_.as_ptr() as *mut std_ranges_owning_view_std_vector_int__std_allocator_int___ ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ >::default() ); std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_3(&raw mut (*this)._M_base, RvalueRef::bind(base_ )) ;
std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ); { temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_48, std_ranges___access__Begin :: operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_48 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ); { temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_49, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_49 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ); { temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_50, std_ranges___access__End :: operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_50 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn end_10 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { let this = (this.as_ptr() as *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ); { temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_51, std_ranges___access__End :: operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_51 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} pub unsafe fn size_11 ( this: LvalueRef<Self> , ) -> usize { let this = (this.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ); return std_ranges___access__Size :: operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_16)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_3(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_fun).write(( * _a0 ) . _M_fun .clone() ); } }
pub static mut _S_arity_132: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_133: std::cell::LazyCell<bool> =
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
    pub unsafe fn operator_call_1_class_std_set_int__ref_const_class__lambda_at_ranges_views_cpp_26_34__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_set_int__std_less_int___std_allocator_int__ >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> i32 > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__{
        let this = (this.as_ptr() as *const std_ranges_views__Transform);
        let r_ = (r_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
        let f_ = (f_.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        return {
            let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * f_ ) .copy_from() ) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_41_30__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> f64 > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__{
        let this = (this.as_ptr() as *const std_ranges_views__Transform);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let f_ = (f_.as_ptr() as *const FnPtr<fn(i32) -> f64>);
        return {
            let mut __v: std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * f_ ) .copy_from() ) ;
            __v
        };
    }
    pub unsafe fn operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___const_class__lambda_at_ranges_views_cpp_65_13__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >,
        f_: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Transform);
        let r_ = (r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ );
        let f_ = (f_.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        {
            temporary!(__tmp_52: std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ = ZeroInitialization::zero_init());
            std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_52, std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_5(&raw mut __tmp_52, RvalueRef::bind(r_ )) )) , ( * f_ ) .copy_from() )
        };
        return;
    }
    pub unsafe fn operator_call_1_class_std_vector_int__const_class__lambda_at_ranges_views_cpp_65_13__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__,
        r_: RvalueRef<CxxVector<i32>>,
        f_: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__Transform);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let f_ = (f_.as_ptr() as *const FnPtr<fn(i32) -> i32>);
        {
            temporary!(__tmp_53: std_ranges_owning_view_std_vector_int__std_allocator_int___ = ZeroInitialization::zero_init());
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_53, std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_2(&raw mut __tmp_53, RvalueRef::bind(r_ )) )) , ( * f_ ) .copy_from() )
        };
        return;
    }
}
pub static mut transform_134: std::cell::LazyCell<std_ranges_views__Transform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Transform>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
    pub __base: std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___,
    pub _M_base: std_ranges_ref_view_intarr3arr_,
    _M_count: isize,
}
impl Upcast<std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___>
    for std_ranges_take_view_std_ranges_ref_view_intarr3arr__
{
    unsafe fn upcast(
        __p: *mut std_ranges_take_view_std_ranges_ref_view_intarr3arr__,
    ) -> *mut std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___ {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___ )
    }
}
impl Downcast<std_ranges_take_view_std_ranges_ref_view_intarr3arr__>
    for std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___,
    ) -> *mut std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
        (derived_ptr!(
            __p,
            std_ranges_take_view_std_ranges_ref_view_intarr3arr__,
            __base
        ) as *mut std_ranges_take_view_std_ranges_ref_view_intarr3arr__)
    }
}
impl std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base_: std_ranges_ref_view_intarr3arr_,
        mut count_: isize,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___ >::default() );
        (&raw mut (*this)._M_base).write(base_);
        (&raw mut (*this)._M_count).write(count_);
    }
    pub unsafe fn begin_6(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges_take_view_std_ranges_ref_view_intarr3arr__);
        {
            {
                return std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn end_8(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_ranges_take_view_std_ranges_ref_view_intarr3arr__);
        {
            {
                return std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) . offset ( ( std_ranges_take_view_std_ranges_ref_view_intarr3arr__::size_10 ( LvalueRef::bind(this ) , ) ) as isize ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn size_10(this: LvalueRef<Const<Self>>) -> u64 {
        let this = (this.as_ptr() as *const std_ranges_take_view_std_ranges_ref_view_intarr3arr__);
        let mut n_ : usize = std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_16)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
        return {
            temporary!(__tmp_54: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_55: u64 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_54 = (n_ as u64));
                temporary!(__tmp_55 = (((*this)._M_count as usize) as u64));
                (*{
                    let __a: *const _ = (&mut __tmp_54);
                    let __b: *const _ = (&mut __tmp_55);
                    if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                })
            }
        };
    }
}
pub static mut __is_empty_view_135: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_empty_view_136: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_137: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_138: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_139: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_140: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_repeat_view_141: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_repeat_view_142: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_arity_143: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_144: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Take {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>
    for std_ranges_views__Take
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Take,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_)
    }
}
impl Downcast<std_ranges_views__Take>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
    ) -> *mut std_ranges_views__Take {
        (derived_ptr!(__p, std_ranges_views__Take, __base) as *mut std_ranges_views__Take)
    }
}
impl std_ranges_views__Take {
    pub unsafe fn operator_call_1_int__ref_arr3arr_long(
        this: LvalueRef<Const<Self>>,
        r_: *mut [i32; 3],
        mut n_: i64,
    ) -> std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
        let this = (this.as_ptr() as *const std_ranges_views__Take);
        {
            {
                {
                    return {
                        let mut __v: std_ranges_take_view_std_ranges_ref_view_intarr3arr__ =
                            ZeroInitialization::zero_init();
                        std_ranges_take_view_std_ranges_ref_view_intarr3arr__::constructor_2(
                            &raw mut __v,
                            {
                                let mut __v: std_ranges_ref_view_intarr3arr_ =
                                    ZeroInitialization::zero_init();
                                std_ranges_ref_view_intarr3arr_::constructor_1_1(&raw mut __v, r_);
                                __v
                            },
                            (n_ as isize),
                        );
                        __v
                    };
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut take_145: std::cell::LazyCell<std_ranges_views__Take> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Take>::default() });
static mut _S_needs_cached_begin_146: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { !((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ { pub __base : std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____ , pub _M_base : std_ranges_ref_view_std_array_int__3__ , _M_count : isize , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3_____0_ , }
impl Upcast<std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____>
    for std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___
{
    unsafe fn upcast(
        __p: *mut std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___,
    ) -> *mut std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____
    {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____ )
    }
}
impl Downcast<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___>
    for std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____,
    ) -> *mut std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
        (derived_ptr!(
            __p,
            std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___,
            __base
        ) as *mut std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___)
    }
}
impl std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_array_int__3__,
        mut count_: isize,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____ >::default() );
        (&raw mut (*this)._M_base).write(base_);
        (&raw mut (*this)._M_count).write(count_);
        (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3_____0_ >::default() );
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub unsafe fn begin_6(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this =
            (this.as_ptr() as *const std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___);
        return ({
            let _x_: *mut i32  = std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
            let _n_: isize = (*this)._M_count;
            let _bound_: *mut i32  = std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
            std_ranges___next_fn::operator_call_4_int_ptr_int_ptr(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_39)),
                ),
                _x_,
                _n_,
                _bound_,
            )
        });
    }
    pub unsafe fn end_8(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this =
            (this.as_ptr() as *const std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___);
        return std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ;
    }
}
pub static mut _S_arity_147: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_148: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Drop {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_>
    for std_ranges_views__Drop
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Drop,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_)
    }
}
impl Downcast<std_ranges_views__Drop>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_,
    ) -> *mut std_ranges_views__Drop {
        (derived_ptr!(__p, std_ranges_views__Drop, __base) as *mut std_ranges_views__Drop)
    }
}
impl std_ranges_views__Drop {
    pub unsafe fn operator_call_1_struct_std_array_int__3__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<[i32; 3]>,
        mut n_: i64,
    ) -> std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
        let this = (this.as_ptr() as *const std_ranges_views__Drop);
        let r_ = (r_.as_ptr() as *mut [i32; 3]);
        {
            {
                {
                    return {
                        let mut __v: std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ =
                            ZeroInitialization::zero_init();
                        std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___::constructor_2(
                            &raw mut __v,
                            {
                                let mut __v: std_ranges_ref_view_std_array_int__3__ =
                                    ZeroInitialization::zero_init();
                                std_ranges_ref_view_std_array_int__3__::constructor_1_1(
                                    &raw mut __v,
                                    LvalueRef::bind(r_),
                                );
                                __v
                            },
                            (n_ as isize),
                        );
                        __v
                    };
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut drop_149: std::cell::LazyCell<std_ranges_views__Drop> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Drop>::default() });
static mut _S_needs_cached_begin_150: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (!(true)) && (!((false) && (false))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ { pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ , pub _M_base : std_ranges_ref_view_std_list_int__std_allocator_int___ , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int______0_ , }
impl Upcast<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____> for std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ { unsafe fn upcast(__p: *mut std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ ) -> *mut std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ ) } }
impl Downcast<std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ ) -> *mut std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____  { (derived_ptr!(__p, std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____, __base) as *mut std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ ) } }
impl std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut r_: std_ranges_ref_view_std_list_int__std_allocator_int___,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ >::default() );
        (&raw mut (*this)._M_base).write(r_);
        (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int______0_ >::default() );
    }
    pub unsafe fn begin_6(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = (this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ );
        return make_reverse_iterator_4 ( std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ) ;
    }
    pub unsafe fn end_8(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = (this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ );
        return make_reverse_iterator_4 ( std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ) ;
    }
}
static mut _S_needs_cached_begin_151: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (!(true)) && (!((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , pub _M_base : std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char______0_ , }
impl Upcast<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn upcast(__p: *mut std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) -> *mut std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) } }
impl Downcast<std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) -> *mut std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  { (derived_ptr!(__p, std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base) as *mut std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ ) } }
impl std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, mut r_: std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() ); (&raw mut (*this)._M_base).write(r_ ); (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char______0_ >::default() ); } pub unsafe fn begin_6 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { temporary!(__tmp_56: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return ( { temporary!(__tmp_56, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_15)) ) , &raw mut __tmp_56 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); make_reverse_iterator_5 ( ParameterObject::bind(& mut __tmp_56) , ) } ) } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = (this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { temporary!(__tmp_57: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return ( { temporary!(__tmp_57, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_14)) ) , &raw mut __tmp_57 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); make_reverse_iterator_5 ( ParameterObject::bind(& mut __tmp_57) , ) } ) } ;
} }
pub static mut __is_reversible_subrange_152: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reversible_subrange_153: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_view_154: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_view_155: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_has_simple_call_op_156: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Reverse {
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_>
    for std_ranges_views__Reverse
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Reverse,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_)
    }
}
impl Downcast<std_ranges_views__Reverse>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_,
    ) -> *mut std_ranges_views__Reverse {
        (derived_ptr!(__p, std_ranges_views__Reverse, __base) as *mut std_ranges_views__Reverse)
    }
}
impl std_ranges_views__Reverse {
    pub unsafe fn operator_call_1_class_std_list_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_list_int__std_allocator_int__>,
    ) -> std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {
        let this = (this.as_ptr() as *const std_ranges_views__Reverse);
        let r_ = (r_.as_ptr() as *mut std_list_int__std_allocator_int__);
        {
            {
                return {
                    let mut __v: std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____  = ZeroInitialization::zero_init();
                    std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_list_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_list_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } ) ;
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_1_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<Vec<libc::c_char> >, ) -> std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____{
        let this = (this.as_ptr() as *const std_ranges_views__Reverse);
        let r_ = (r_.as_ptr() as *mut Vec<libc::c_char>);
        {
            {
                return {
                    let mut __v: std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
                    std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } ) ;
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut reverse_157: std::cell::LazyCell<std_ranges_views__Reverse> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Reverse>::default() });
pub static mut elements_158: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_159: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_> for std_set_int__std_less_int___std_allocator_int__ { unsafe fn upcast(__p: *mut std_set_int__std_less_int___std_allocator_int__ ) -> *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ) } }
impl Downcast<std_set_int__std_less_int___std_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ ) -> *mut std_set_int__std_less_int___std_allocator_int__  { (derived_ptr!(__p, std_set_int__std_less_int___std_allocator_int__, __base) as *mut std_set_int__std_less_int___std_allocator_int__ ) } }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
    }
}
pub unsafe fn test_b_1_160() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 1, 4, 2,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    object!(s, (std_set_int__std_less_int___std_allocator_int__), |s| {
        temporary!(__tmp_59: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_58: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            s,
            ParameterObject::bind(temporary!(
                __tmp_58 =
                    CxxInitializerList::new((temporary!(__tmp_59 = [3, 1, 2,]) as *const i32), 3)
            )),
        )
    });
    {
        temporary!(__tmp_60: std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ = { temporary!(__tmp_63: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());temporary!(__tmp_62: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ = ZeroInitialization::zero_init());temporary!(__tmp_61: std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ = ZeroInitialization::zero_init());temporary!(__tmp_65: FnPtr<fn(i32 ,) -> bool > = ZeroInitialization::zero_init());temporary!(__tmp_64: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ = ZeroInitialization::zero_init());temporary!(__tmp_60, ( { temporary!(__tmp_61 = ( { let _r_: *mut std_set_int__std_less_int___std_allocator_int__  = & mut s ; temporary!(__tmp_62 = ( { temporary!(__tmp_63 = FnPtr::<fn(i32 ,) -> i32 >::new ( | mut x : i32 , | -> i32 { unsafe { return ( ( x ) * ( x ) ) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_26_34_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_134)) . __base ) , RvalueRef ::bind ( & mut __tmp_63 ) , ) } ) ); operator_bitor_100 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_62 ) , ) } ) ); temporary!(__tmp_64 = ( { temporary!(__tmp_65 = FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { unsafe { return ( ( x ) > ( 1 ) ) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_views_cpp_27_31_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut filter_119)) . __base ) , RvalueRef ::bind ( & mut __tmp_65 ) , ) } ) ); operator_bitor_101 ( &raw mut __tmp_60 , RvalueRef ::bind ( & mut __tmp_61 ) , RvalueRef ::bind ( & mut __tmp_64 ) , ) } ) ) } ;
        let mut __begin1 : std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator = std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator = std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__::end ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator  = & __begin1 ;
            operator_eq_112(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    object!(l, (std_list_int__std_allocator_int__), |l| {
        temporary!(__tmp_67: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_66: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_list_int__std_allocator_int__::constructor_6(
            l,
            ParameterObject::bind(temporary!(
                __tmp_66 =
                    CxxInitializerList::new((temporary!(__tmp_67 = [1, 2, 3,]) as *const i32), 3)
            )),
            LvalueRef::bind(temporary!(__tmp_68 = CxxAllocator::zero_init())),
        )
    });
    {
        temporary!(__tmp_69: std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ = temporary!(__tmp_69 = ( { let _r_: *mut std_list_int__std_allocator_int__  = & mut l ; operator_bitor_102 ( LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_157)) ) , ) } ) ) ;
        let mut __begin1 : std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ = std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____::begin_6 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1: std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ =
            std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____::end_8(
                LvalueRef::bind(&raw mut (*__range1)),
            );
        'loop_: while !({
            let _a: *const std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ =
                &__begin1;
            operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = ( * ((std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut i32 ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::operator_inc_8(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    let mut a: [i32; 3] = ([7, 8, 9]);
    {
        temporary!(__tmp_70: std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ = ZeroInitialization::zero_init());
        let __range1: *mut std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ = {
            temporary!(__tmp_72: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_71: std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ = ZeroInitialization::zero_init());
            temporary!(
                __tmp_70 = ({
                    let _r_: *mut [i32; 3] = &mut a;
                    temporary!(
                        __tmp_71 = ({
                            temporary!(__tmp_72 = 1);
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut drop_149)) . __base ) , RvalueRef ::bind ( & mut __tmp_72 ) , )
                        })
                    );
                    operator_bitor_103(LvalueRef::bind(_r_), RvalueRef::bind(&mut __tmp_71))
                })
            )
        };
        let mut __begin1: *mut i32 =
            std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___::begin_6(LvalueRef::bind(
                &raw const (*__range1),
            ));
        let mut __end1: *mut i32 =
            std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___::end_8(LvalueRef::bind(
                &raw const (*__range1),
            ));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    let mut c: [i32; 3] = [4, 5, 6];
    {
        temporary!(__tmp_73: std_ranges_take_view_std_ranges_ref_view_intarr3arr__ = ZeroInitialization::zero_init());
        let __range1: *mut std_ranges_take_view_std_ranges_ref_view_intarr3arr__ = {
            temporary!(__tmp_75: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_74: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ = ZeroInitialization::zero_init());
            temporary!(
                __tmp_73 = ({
                    let _r_: *mut [i32; 3] = &mut c;
                    temporary!(
                        __tmp_74 = ({
                            temporary!(__tmp_75 = 2);
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_145)) . __base ) , RvalueRef ::bind ( & mut __tmp_75 ) , )
                        })
                    );
                    operator_bitor_104(_r_, RvalueRef::bind(&mut __tmp_74))
                })
            )
        };
        let mut __begin1: *mut i32 = std_ranges_take_view_std_ranges_ref_view_intarr3arr__::begin_6(
            LvalueRef::bind(&raw const (*__range1)),
        );
        let mut __end1: *mut i32 = std_ranges_take_view_std_ranges_ref_view_intarr3arr__::end_8(
            LvalueRef::bind(&raw const (*__range1)),
        );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
        }
    }
    let mut t: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_t = DestroyGuard::new(&raw mut t);
    {
        temporary!(__tmp_76: std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ = temporary!(__tmp_76 = ( { let _r_: *mut Vec<libc::c_char>  = & mut t ; operator_bitor_105 ( LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_157)) ) , ) } ) ) ;
        let mut __begin1 : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ = std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_6 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ = std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_8 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = & __begin1 ;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut ch : libc::c_char = ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut libc::c_char ) ) ;
                libc::putchar((ch as i32));
            }
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    let mut e : std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ = { temporary!(__tmp_78: FnPtr<fn(i32 ,) -> f64 > = ZeroInitialization::zero_init());temporary!(__tmp_77: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ = ZeroInitialization::zero_init());( { let _r_: *mut CxxVector<i32>  = & mut v ; temporary!(__tmp_77 = ( { temporary!(__tmp_78 = FnPtr::<fn(i32 ,) -> f64 >::new ( | mut x : i32 , | -> f64 { unsafe { return ( ( ( x as f64 ) ) + ( 0.5_f64 ) ) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_41_30_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_134)) . __base ) , RvalueRef ::bind ( & mut __tmp_78 ) , ) } ) ); operator_bitor_106 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_77 ) , ) } ) } ;
    object!(d, (CxxVector<f64>), |d| {
        temporary!(__tmp_79: CxxAllocator<f64> = ZeroInitialization::zero_init());
        ({
            let _first: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_  = std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__::begin_5 ( LvalueRef::bind(&raw mut e ) , ) ;
            let _last: std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_  = std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__::end_8 ( LvalueRef::bind(&raw mut e ) , ) ;
            temporary!(__tmp_79 = CxxAllocator::zero_init());
            vector_construct_values_161(d, _first, _last, LvalueRef::bind(&mut __tmp_79))
        })
    });
    libc::printf(
        c"%.1f %zu\n".as_ptr() as *const libc::c_char,
        (*(d).element((0_usize))),
        ((d).size()),
    );
}
pub unsafe fn test_b_2_162() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 1, 4, 2,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    let mut in_: Stream = {
        temporary!(__tmp_80: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_80 = std::slice::from_raw_parts(
                        (c"1 2 3 x".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"1 2 3 x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    {
        temporary!(__tmp_81: std_ranges_basic_istream_view_int__char__std_char_traits_char__ = ZeroInitialization::zero_init());
        let __range1: *mut std_ranges_basic_istream_view_int__char__std_char_traits_char__ = temporary!(
            __tmp_81,
            std_ranges_basic_istream_view_int__char__std_char_traits_char__::constructor_1(
                &raw mut __tmp_81,
                LvalueRef::bind(&mut in_)
            )
        );
        let mut __begin1: std_ranges_basic_istream_view_int__char___Iterator =
            std_ranges_basic_istream_view_int__char__std_char_traits_char__::begin(
                LvalueRef::bind(&raw mut (*__range1)),
            );
        let mut __end1: std_default_sentinel_t =
            std_ranges_basic_istream_view_int__char__std_char_traits_char__::end(LvalueRef::bind(
                &raw const (*__range1),
            ));
        'loop_: while !({
            let _x_: *const std_ranges_basic_istream_view_int__char___Iterator = &__begin1;
            operator_eq_88(LvalueRef::bind(_x_), __end1)
        }) {
            'for_body: {
                let mut x: i32 =
                    (*((std_ranges_basic_istream_view_int__char___Iterator::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *mut i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std_ranges_basic_istream_view_int__char___Iterator::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    let mut in2: Stream = {
        temporary!(__tmp_82: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_82 = std::slice::from_raw_parts(
                        (c"a bb".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"a bb".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in2 = DestroyGuard::new(&raw mut in2);
    {
        temporary!(__tmp_83: std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ = temporary!(__tmp_83, std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call_1_char_struct_std_char_traits_char_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut istream_90)) ) , &raw mut __tmp_83 , LvalueRef ::bind ( & mut in2 ) , ) ) ;
        let mut __begin1 : std_ranges_basic_istream_view_std_basic_string_char___char___Iterator = std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_default_sentinel_t = std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::end ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_basic_istream_view_std_basic_string_char___char___Iterator =
                &__begin1;
            operator_eq_89(LvalueRef::bind(_x_), __end1)
        }) {
            'for_body: {
                let w : *mut Vec<libc::c_char> = & mut ( * ((std_ranges_basic_istream_view_std_basic_string_char___char___Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, ((*w).as_ptr()));
            }
            std_ranges_basic_istream_view_std_basic_string_char___char___Iterator::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    std_ranges___copy_fn::operator_call_2_class_std_vector_int__ref_class_std_ostream_iterator_int_(
        LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut copy_64))),
        LvalueRef::bind(&mut v),
        {
            let mut __v: std_ostream_iterator_int__char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                &raw mut __v,
                LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                c",".as_ptr(),
            );
            __v
        },
    );
    {
        (*libcc2rs::cout_unsafe()).endl();
    };
}
pub unsafe fn test_b_3_163() {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 1, 4, 2,]) as *const i32), 5)))
                .bind_parameter_object(),
        )
    ));
    let mut cap: i32 = 3;
    object!(big, (std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ), |big| { temporary!(__tmp_85: FnPtr<fn(i32 ,) -> bool > = ZeroInitialization::zero_init());temporary!(__tmp_84: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ = ZeroInitialization::zero_init());( { let _r_: *mut CxxVector<i32>  = & mut v ; temporary!(__tmp_84 = ( { temporary!(__tmp_85 = lambda! ( { let cap : i32 = cap ;
} , | mut x : i32 , | -> bool { return ( ( x ) > ( cap ) ) ;
} ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_views_cpp_61_29_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut filter_119)) . __base ) , RvalueRef ::bind ( & mut __tmp_85 ) , ) } ) ); operator_bitor_107 ( big , LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_84 ) , ) } )  });
    libc:: printf ( c"%d %d " .as_ptr() as *const libc::c_char , ( ( std_ranges___distance_fn :: operator_call_3_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_38)) ) , LvalueRef ::bind ( & mut big ) , ) as i32 ) ) , ( ( * ((std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::front_16 ( LvalueRef::bind(&raw mut big . __base ) , ) ).as_ptr() as *mut i32 ) ) ) , ) ;
    libc:: printf ( c"%d " .as_ptr() as *const libc::c_char , ( ( std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::empty_6 ( LvalueRef::bind(&raw mut big . __base ) , ) as i32 ) ) , ) ;
    let mut even: FnPtr<fn(i32) -> bool> = FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
        unsafe {
            return (((x) % (2)) == (0));
        }
    });
    let mut sq: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
        unsafe {
            return ((x) * (x));
        }
    });
    let mut pipe : std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ = { temporary!(__tmp_86: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ = ZeroInitialization::zero_init());temporary!(__tmp_87: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ = ZeroInitialization::zero_init());( { temporary!(__tmp_86 = std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_views_cpp_64_15__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut filter_119)) . __base ) , LvalueRef ::bind ( & mut even ) , ) ); temporary!(__tmp_87 = std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_134)) . __base ) , LvalueRef ::bind ( & mut sq ) , ) ); operator_bitor_110 ( RvalueRef ::bind ( & mut __tmp_86 ) , RvalueRef ::bind ( & mut __tmp_87 ) , ) } ) } ;
    {
        temporary!(__tmp_88: std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ = temporary!(__tmp_88, ( { let _r_: *mut CxxVector<i32>  = & mut v ; operator_bitor_108 ( &raw mut __tmp_88 , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & mut pipe ) , ) } ) ) ;
        let mut __begin1 : std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ = std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__::begin_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ = std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__::end_8 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  = & __begin1 ;
            operator_eq_125(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    object!(own, (std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ), |own| { temporary!(__tmp_89: CxxVector<i32> = ZeroInitialization::zero_init());temporary!(__tmp_90: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ = ZeroInitialization::zero_init());( { temporary!(__tmp_89, Constructor::construct((&raw mut __tmp_89), ((& mut (CxxInitializerList::new(((& mut ([ 1 , 2 , 3 , ] )  as *const i32 )), 3) )).bind_parameter_object(),)) ); temporary!(__tmp_90 = std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_134)) . __base ) , LvalueRef ::bind ( & mut sq ) , ) ); operator_bitor_109 ( own , RvalueRef ::bind ( & mut __tmp_89 ) , RvalueRef ::bind ( & mut __tmp_90 ) , ) } )  });
    {
        let mut __begin1 : std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ = std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::begin_5 ( LvalueRef::bind(&raw mut own ) , ) ;
        let mut __end1 : std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ = std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::end_8 ( LvalueRef::bind(&raw mut own ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_  = & __begin1 ;
            operator_eq_126(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, (x));
            }
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char , ( std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ :: operator_index_20_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13__ ( LvalueRef::bind(&raw mut own . __base ) , 1_i64 , ) ) , ( ( std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::size_11 ( LvalueRef::bind(&raw mut own ) , ) as i32 ) ) , ) ;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_b_1_160();
    test_b_2_162();
    test_b_3_163();
    return 0;
}
pub unsafe fn ref_113(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> *mut FnPtr<fn(i32) -> bool> {
    let object = (object.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn ref_114(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> *mut FnPtr<fn(i32) -> bool> {
    let object = (object.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn ref_116(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> *mut FnPtr<fn(i32) -> bool> {
    let object = (object.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn reference_wrapper_operator_Call_44(
    wrapper: LvalueRef<Const<*mut FnPtr<fn(i32) -> bool>>>,
    args: RvalueRef<i32>,
) -> bool {
    let wrapper = (wrapper.as_ptr() as *const *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_45(LvalueRef::bind((*wrapper)), RvalueRef::bind(args));
}
pub unsafe fn reference_wrapper_operator_Call_49(
    wrapper: LvalueRef<Const<*mut FnPtr<fn(i32) -> bool>>>,
    args: LvalueRef<i32>,
) -> bool {
    let wrapper = (wrapper.as_ptr() as *const *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_50(LvalueRef::bind((*wrapper)), LvalueRef::bind(args));
}
pub unsafe fn reference_wrapper_operator_Call_52(
    wrapper: LvalueRef<Const<*mut FnPtr<fn(i32) -> bool>>>,
    args: LvalueRef<i32>,
) -> bool {
    let wrapper = (wrapper.as_ptr() as *const *mut FnPtr<fn(i32) -> bool>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_53(LvalueRef::bind((*wrapper)), LvalueRef::bind(args));
}
pub unsafe fn raw_address_164(
    object: LvalueRef<std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >,
) -> *mut ::libc::c_void {
    let object = (object.as_ptr() as *mut std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ );
    return ((object) as *const ::libc::c_void).cast_mut();
}
pub unsafe fn raw_address_165(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> *mut ::libc::c_void {
    let object = (object.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    return ((object) as *const ::libc::c_void).cast_mut();
}pub unsafe fn construct_at_111 ( mut location : *mut std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , args_1: LvalueRef<Const<Tag<()> >>, args_2: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>, ) -> *mut std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__{
    let args_1 = (args_1.as_ptr() as *const Tag<()>);
    let args_2 = (args_2.as_ptr() as *const std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ );
    {
        return {
            let __p: *mut std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__  = (raw_address_164 ( LvalueRef ::bind ( & mut ( * location ) ) , ) ).cast();
            std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::constructor_2_1(__p, ( * args_1 ) , LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_86(
    mut location: *mut FnPtr<fn(i32) -> bool>,
    args: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
) -> *mut FnPtr<fn(i32) -> bool> {
    let args = (args.as_ptr() as *const FnPtr<fn(i32) -> bool>);
    {
        return {
            let __p: *mut FnPtr<fn(i32) -> bool> =
                (raw_address_165(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).copy_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn construct_at_87(
    mut location: *mut FnPtr<fn(i32) -> bool>,
    args: RvalueRef<FnPtr<fn(i32) -> bool>>,
) -> *mut FnPtr<fn(i32) -> bool> {
    let args = (args.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    {
        return {
            let __p: *mut FnPtr<fn(i32) -> bool> =
                (raw_address_165(LvalueRef::bind(&mut (*location)))).cast();
            (__p).write((*args).move_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn array_begin_12(self_: LvalueRef<[i32; 3]>) -> *mut i32 {
    let self_ = (self_.as_ptr() as *mut [i32; 3]);
    return (*self_).as_mut_ptr();
}
pub unsafe fn array_end_13(self_: LvalueRef<[i32; 3]>) -> *mut i32 {
    let self_ = (self_.as_ptr() as *mut [i32; 3]);
    return (*self_).as_mut_ptr().offset((3_u64) as isize);
}
pub unsafe fn __normal_iterator_operator_Spaceship_123(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<i32>);
    let b = (b.as_ptr() as *const RandomAccessIterator<i32>);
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
pub unsafe fn __normal_iterator_operator_Spaceship_130(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<i32>);
    let b = (b.as_ptr() as *const RandomAccessIterator<i32>);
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
pub unsafe fn vector_construct_values_161(
    __return: *mut CxxVector<f64>,
    mut first : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_,
    mut last : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_,
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<f64>);
    object!(result, (CxxVector<f64>), |result| Constructor::construct(
        (result),
        ((allocator).bind_lvalue_const(),)
    ));
    'loop_: while !({
        let _x_: *const std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_  = & first ;
        operator_eq_121(LvalueRef::bind(_x_), LvalueRef::bind(&last))
    }) {
        'for_body: {
            &mut *CxxVector::emplace_back((& mut result ).bind_lvalue(), std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ) ;
        }
        std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type IndirectionResult = i32 ; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> i32 { let a = (a.as_ptr() as *const Self ); Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Swappable for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type IndirectionResult = f64 ; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> f64 { let a = (a.as_ptr() as *const Self ); Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ( { let _x_: *const Self  = a ; operator_eq_121 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); let b = (b.as_ptr() as *const Self ); __return .write ( ! ( ( { let _x_: *const Self  = a ; operator_eq_121 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) } ) ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) .clone() ) ;
} }
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_sentinel_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_6);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_7);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_8);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_9);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_10);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_11);
    std::cell::LazyCell::force(&*&raw const begin_14);
    std::cell::LazyCell::force(&*&raw const end_15);
    std::cell::LazyCell::force(&*&raw const size_16);
    std::cell::LazyCell::force(&*&raw const empty_17);
    std::cell::LazyCell::force(&*&raw const data_18);
    std::cell::LazyCell::force(&*&raw const enable_view_20);
    std::cell::LazyCell::force(&*&raw const enable_view_21);
    std::cell::LazyCell::force(&*&raw const enable_view_22);
    std::cell::LazyCell::force(&*&raw const enable_view_23);
    std::cell::LazyCell::force(&*&raw const enable_view_24);
    std::cell::LazyCell::force(&*&raw const enable_view_25);
    std::cell::LazyCell::force(&*&raw const enable_view_26);
    std::cell::LazyCell::force(&*&raw const enable_view_27);
    std::cell::LazyCell::force(&*&raw const enable_view_28);
    std::cell::LazyCell::force(&*&raw const enable_view_29);
    std::cell::LazyCell::force(&*&raw const enable_view_30);
    std::cell::LazyCell::force(&*&raw const enable_view_31);
    std::cell::LazyCell::force(&*&raw const enable_view_32);
    std::cell::LazyCell::force(&*&raw const enable_view_33);
    std::cell::LazyCell::force(&*&raw const enable_view_34);
    std::cell::LazyCell::force(&*&raw const enable_view_35);
    std::cell::LazyCell::force(&*&raw const __is_initializer_list_36);
    std::cell::LazyCell::force(&*&raw const advance_37);
    std::cell::LazyCell::force(&*&raw const distance_38);
    std::cell::LazyCell::force(&*&raw const next_39);
    std::cell::LazyCell::force(&*&raw const prev_40);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_58);
    std::cell::LazyCell::force(&*&raw const __is_normal_iterator_59);
    std::cell::LazyCell::force(&*&raw const __is_reverse_iterator_60);
    std::cell::LazyCell::force(&*&raw const __is_reverse_iterator_61);
    std::cell::LazyCell::force(&*&raw const __is_move_iterator_62);
    std::cell::LazyCell::force(&*&raw const copy_64);
    std::cell::LazyCell::force(&*&raw const find_if_66);
    std::cell::LazyCell::force(&*&raw const __is_span_84);
    std::cell::LazyCell::force(&*&raw const __is_span_85);
    std::cell::LazyCell::force(&*&raw const istream_90);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_97);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_98);
    std::cell::LazyCell::force(&*&raw const _S_arity_117);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_118);
    std::cell::LazyCell::force(&*&raw const filter_119);
    std::cell::LazyCell::force(&*&raw const _S_arity_132);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_133);
    std::cell::LazyCell::force(&*&raw const transform_134);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_135);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_136);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_137);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_138);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_139);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_140);
    std::cell::LazyCell::force(&*&raw const __is_repeat_view_141);
    std::cell::LazyCell::force(&*&raw const __is_repeat_view_142);
    std::cell::LazyCell::force(&*&raw const _S_arity_143);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_144);
    std::cell::LazyCell::force(&*&raw const take_145);
    std::cell::LazyCell::force(&*&raw const _S_needs_cached_begin_146);
    std::cell::LazyCell::force(&*&raw const _S_arity_147);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_148);
    std::cell::LazyCell::force(&*&raw const drop_149);
    std::cell::LazyCell::force(&*&raw const _S_needs_cached_begin_150);
    std::cell::LazyCell::force(&*&raw const _S_needs_cached_begin_151);
    std::cell::LazyCell::force(&*&raw const __is_reversible_subrange_152);
    std::cell::LazyCell::force(&*&raw const __is_reversible_subrange_153);
    std::cell::LazyCell::force(&*&raw const __is_reverse_view_154);
    std::cell::LazyCell::force(&*&raw const __is_reverse_view_155);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_156);
    std::cell::LazyCell::force(&*&raw const reverse_157);
    std::cell::LazyCell::force(&*&raw const elements_158);
    std::cell::LazyCell::force(&*&raw const elements_159);
}
