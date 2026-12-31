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
    pub fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_int(this: LvalueRef<Const<Self>>, t_: RvalueRef<i32>) -> RvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return RvalueRef::bind((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
libcc2rs::shared_static!(
    pub static default_sentinel_0: Value<std_default_sentinel_t> =
        Rc::new(RefCell::new(<std_default_sentinel_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8> >, ) { let base = base.as_pointer(); Constructor::construct((field_ptr!(this, base_)), (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i8 > { let this = this.const_cast(); object!(position, (RandomAccessIterator<i8> ), |position| Constructor::construct((position.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { type DifferenceType = isize ; type ValueType = i8 ; type Pointer = Ptr< i8 > ; type Reference = LvalueRef<i8 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_list_iterator_int__false_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_list_iterator_int__false_> =
            Rc::new(RefCell::new(this.with(|__s| __s.base_.clone())));
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                            LvalueRef::bind((a).clone()),
                        )
                    })
                ))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::base(
                            LvalueRef::bind((b).clone()),
                        )
                    })
                ))
            );
            operator_eq_2(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, ( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_3, ( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn make_reverse_iterator_4(
    mut it: std___cpp2rust_list_iterator_int__false_,
) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    return {
        let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::constructor_2(
            __v.as_pointer(),
            (it).clone(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn make_reverse_iterator_5 ( it : ParameterObject<RandomAccessIterator<i8> > , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let it = it.as_pointer();
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_4, Constructor::construct((__tmp_4.as_pointer()), (((it ).clone()).bind_lvalue_const(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
libcc2rs::shared_static!(
    pub static disable_sized_range_6: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static disable_sized_range_7: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static disable_sized_range_8: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static disable_sized_range_9: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static disable_sized_range_10: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static disable_sized_range_11: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_list_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_array_int__3__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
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
    fn _S_noexcept_1_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref()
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
    fn _S_noexcept_1_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(t_ , __base) ) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                    )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                    )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_list_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_list_int__std_allocator_int__>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_list_int__std_allocator_int__::begin_19(LvalueRef::bind((t_).clone()))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_list_int__std_allocator_int___>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_ref_view_std_list_int__std_allocator_int___::begin(LvalueRef::bind(
                        (t_).clone(),
                    ))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_list_int__std_allocator_int___>>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_list_int__std_allocator_int___::begin(LvalueRef::bind(
                        (t_).clone(),
                    ))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Box<[i32]>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({ array_begin_12(LvalueRef::bind((t_).clone())) });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_array_int__3__>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_ref_view_std_array_int__3__::begin(LvalueRef::bind((t_).clone()))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_array_int__3__>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_array_int__3__::begin(LvalueRef::bind((t_).clone()))
                });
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
    pub fn operator_call_2_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_intarr3arr_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({ std_ranges_ref_view_intarr3arr_::begin(LvalueRef::bind((t_).clone())) });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_intarr3arr_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({ std_ranges_ref_view_intarr3arr_::begin(LvalueRef::bind((t_).clone())) });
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
                __return.write(RandomAccessIterator::Vec((t_.decay())));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                ({
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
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
                ({
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__::begin ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::begin ( LvalueRef::bind((t_ ).clone()) , )
                });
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
    pub fn operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_owning_view_std_vector_int__std_allocator_int___::begin_9(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                ({
                    std_ranges_owning_view_std_vector_int__std_allocator_int___::begin_11(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >>, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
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
    fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_set_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_list_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_list_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_struct_std_array_int__3__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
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
    fn _S_noexcept_1_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref()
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
    fn _S_noexcept_1_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(t_ , __base) ) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                    )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_set_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                    )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_list_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_list_int__std_allocator_int__>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind((t_).clone()))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_list_int__std_allocator_int___>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_ref_view_std_list_int__std_allocator_int___::end(LvalueRef::bind(
                        (t_).clone(),
                    ))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_list_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_list_int__std_allocator_int___>>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_list_int__std_allocator_int___::end(LvalueRef::bind(
                        (t_).clone(),
                    ))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Box<[i32]>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({ array_end_13(LvalueRef::bind((t_).clone())) });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_array_int__3__>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_ref_view_std_array_int__3__::end(LvalueRef::bind((t_).clone()))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_array_int__3__>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_array_int__3__::end(LvalueRef::bind((t_).clone()))
                });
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
    pub fn operator_call_2_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_intarr3arr_>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({ std_ranges_ref_view_intarr3arr_::end(LvalueRef::bind((t_).clone())) });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_intarr3arr_>>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({ std_ranges_ref_view_intarr3arr_::end(LvalueRef::bind((t_).clone())) });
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                ({
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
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
                ({
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__::end ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::end ( LvalueRef::bind((t_ ).clone()) , )
                });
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
    pub fn operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_owning_view_std_vector_int__std_allocator_int___::end_10(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                ({
                    std_ranges_owning_view_std_vector_int__std_allocator_int___::end_12(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >>, ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_{
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::end_10 ( LvalueRef::bind((t_ ).clone()) , )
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
    fn _S_noexcept_1_struct_std_array_int__3__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_struct_std_array_int__3____ref() -> bool {
        {
            {
                return false;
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
    fn _S_noexcept_1_const_class_std_ranges_ref_view_intarr3arr__ref() -> bool {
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
    fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_owning_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Box<[i32]>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return 3;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_array_int__3__>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_ref_view_std_array_int__3__::size(LvalueRef::bind((t_).clone()))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_int__ref_arr3arr(this: LvalueRef<Const<Self>>, t_: Ptr<i32>) -> usize {
        let this = this.const_cast();
        {
            return (3 as usize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_intarr3arr_>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({ std_ranges_ref_view_intarr3arr_::size(LvalueRef::bind((t_).clone())) });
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
    pub fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return (*t_.upgrade().deref()).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_owning_view_std_vector_int__std_allocator_int___::size_15(
                        LvalueRef::bind((t_).clone()),
                    )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_owning_view_std_vector_int__std_allocator_int___>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return ({
                    std_ranges_owning_view_std_vector_int__std_allocator_int___::size_16(
                        LvalueRef::bind((t_).clone()),
                    )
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
pub struct std_ranges___access__Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
libcc2rs::shared_static!(
    pub static begin_14: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
libcc2rs::shared_static!(
    pub static end_15: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
libcc2rs::shared_static!(
    pub static size_16: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
libcc2rs::shared_static!(
    pub static empty_17: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
libcc2rs::shared_static!(
    pub static data_18: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_intarr3arr__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{}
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
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___
{}
impl std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ { fn _M_derived_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ > { let this = this.as_pointer(); const _: () = assert!(true , "derived_from<_Derived, view_interface<_Derived>>"); ;
;
const _: () = assert!(true , "view<_Derived>"); ;
;
return LvalueRef ::bind ( ((this ).clone()).derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__, __base)) ) ;
} pub fn empty_6 ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); return ( { std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::_S_empty_4_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29__ ( LvalueRef ::bind ( (( { std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::_M_derived_1 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , ) } ) ;
} pub fn front_16 ( this: LvalueRef<Self> , ) -> LvalueRef<i32 > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return LvalueRef ::bind ( { temporary!(__tmp_5: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator :: operator_deref ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (( { std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::_M_derived_1 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , ) } ) )))) , ) } ) ).as_pointer() } ) ;
} fn _S_empty_4_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29__ ( t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) -> bool { let t_ = t_.as_pointer(); return { temporary!(__tmp_6: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (t_ ).clone() ) , ) } ) ))); temporary!(__tmp_7 = Rc::new(RefCell::new(( { std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (t_ ).clone() ) , ) } ) ))); operator_eq_19 ( LvalueRef ::bind ( __tmp_6.as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ {
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___
{}
impl std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ { fn _M_derived_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > { let this = this.as_pointer(); const _: () = assert!(true , "derived_from<_Derived, view_interface<_Derived>>"); ;
;
const _: () = assert!(true , "view<_Derived>"); ;
;
return LvalueRef ::bind ( ((this ).clone()).derived_ptr::<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__>(offset_of_field!(std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__, __base)) ) ;
} pub fn operator_index_20_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13__ ( this: LvalueRef<Self> , mut n_ : i64 , ) -> i32 { let this = this.as_pointer(); return { temporary!(__tmp_8: Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_index ( LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13___ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (( { std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___::_M_derived_1 ( LvalueRef::bind(this.clone()) , ) } ) ).as_pointer() ) , ) } ) )))) , n_ , ) } ) } ;
} }
libcc2rs::shared_static!(
    pub static enable_view_20: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
libcc2rs::shared_static!(
    pub static enable_view_21: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_22: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_23: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
libcc2rs::shared_static!(
    pub static enable_view_24: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_25: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
libcc2rs::shared_static!(
    pub static enable_view_26: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_27: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_28: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
libcc2rs::shared_static!(
    pub static enable_view_29: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_30: Value<bool> = Rc::new(RefCell::new((false) || (false)));
);
libcc2rs::shared_static!(
    pub static enable_view_31: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_32: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_33: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_34: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_35: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static __is_initializer_list_36: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
impl std_ranges___advance_fn {
    pub fn operator_call_1_int_ptr(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<Ptr<i32>>,
        mut n_: isize,
    ) {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            {
                let _ptr = it_.clone();
                _ptr.write(_ptr.read() + n_)
            };
        }
    }
    pub fn operator_call_2_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<Ptr<i32>>,
        mut bound_: Ptr<i32>,
    ) {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            it_.write((bound_).clone());
        }
    }
    pub fn operator_call_3_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<Ptr<i32>>,
        mut n_: isize,
        mut bound_: Ptr<i32>,
    ) -> isize {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            let mut diff_: i64 = ((bound_).clone() - (it_.read())) as i64;
            if (diff_ == 0_i64) {
                return n_;
            } else if if (diff_ > 0_i64) {
                (n_ >= (diff_ as isize))
            } else {
                (n_ <= (diff_ as isize))
            } {
                std_ranges___advance_fn::operator_call_2_int_ptr_int_ptr(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((it_).clone()),
                    (bound_).clone(),
                );
                return (((n_ as i64) - diff_) as isize);
            } else if (n_ != 0_isize) {
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    {}
                }
                std_ranges___advance_fn::operator_call_1_int_ptr(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((it_).clone()),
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
libcc2rs::shared_static!(
    pub static advance_37: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
impl std_ranges___distance_fn {
    pub fn operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator(
        this: LvalueRef<Const<Self>>,
        first_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator,
        last_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator,
    ) -> i64 {
        let this = this.const_cast();
        let first_ : Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >  = Rc::new(RefCell::new(first_)) ;
        let last_ : Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >  = Rc::new(RefCell::new(last_)) ;
        let mut n_: i64 = 0_i64;
        'loop_: while !({
            operator_eq_19(
                LvalueRef::bind(first_.as_pointer()),
                LvalueRef::bind(last_.as_pointer()),
            )
        }) {
            std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator :: operator_inc_8 ( LvalueRef::bind(first_ .as_pointer() ) , ) ;
            n_.prefix_inc();
        }
        return n_;
    }
    pub fn operator_call_3_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >,
    ) -> i64 {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return ({
                std_ranges___distance_fn :: operator_call_1_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator_struct_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29____Iterator ( LvalueRef::bind((( this ) ).clone()) , ( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) } ) , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) } ) , )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static distance_38: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___next_fn {}
impl std_ranges___next_fn {
    pub fn operator_call_4_int_ptr_int_ptr(
        this: LvalueRef<Const<Self>>,
        x_: Ptr<i32>,
        mut n_: isize,
        mut bound_: Ptr<i32>,
    ) -> Ptr<i32> {
        let this = this.const_cast();
        let x_: Value<Ptr<i32>> = Rc::new(RefCell::new(x_));
        std_ranges___advance_fn::operator_call_3_int_ptr_int_ptr(
            LvalueRef::bind(advance_37.with(|v| v.as_pointer())),
            LvalueRef::bind(x_.as_pointer()),
            n_,
            (bound_).clone(),
        );
        return (*x_.borrow()).clone();
    }
}
libcc2rs::shared_static!(
    pub static next_39: Value<std_ranges___next_fn> =
        Rc::new(RefCell::new(<std_ranges___next_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
libcc2rs::shared_static!(
    pub static prev_40: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __invoke_41(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: LvalueRef<Const<i32>>) -> i32 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_42(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind(
            ({
                std_identity::operator_call_1_int(
                    LvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_43(f: LvalueRef<Ptr<FnPtr<fn(i32) -> bool>>>, args: RvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            reference_wrapper_operator_Call_44(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_45(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: RvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_46(f: LvalueRef<FnPtr<fn(i32) -> f64>>, args: LvalueRef<i32>) -> f64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_47(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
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
pub fn __invoke_48(f: LvalueRef<Ptr<FnPtr<fn(i32) -> bool>>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            reference_wrapper_operator_Call_49(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_50(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_51(f: LvalueRef<Ptr<FnPtr<fn(i32) -> bool>>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            reference_wrapper_operator_Call_52(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_53(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_54(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_55(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: LvalueRef<Const<i32>>) -> i32 {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_56(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: LvalueRef<Const<i32>>) -> i32 {
    let f = f.const_cast();
    let args = args.const_cast();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_57(f: LvalueRef<Const<FnPtr<fn(i32) -> f64>>>, args: LvalueRef<i32>) -> f64 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    pub static __is_normal_iterator_58: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_normal_iterator_59: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reverse_iterator_60: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reverse_iterator_61: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_move_iterator_62: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub in_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(16)]
    pub out: std_ostream_iterator_int__char__std_char_traits_char__,
}pub fn __copy_or_move_63 ( first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , result_ : std_ostream_iterator_int__char__std_char_traits_char__ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___{
    let first_ = first_.as_pointer();
    let last_ = last_.as_pointer();
    let result_: Value<std_ostream_iterator_int__char__std_char_traits_char__> =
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
                                        std_ostream_iterator_int__char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind((( { std_ostream_iterator_int__char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(result_ .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first_ ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                                    }
                                    PrefixIncrement::prefix_increment(
                                        ((first_).clone()).bind_lvalue(),
                                    )
                                    .as_pointer();
                                    std_ostream_iterator_int__char__std_char_traits_char__ :: operator_inc_5 ( LvalueRef::bind(result_ .as_pointer() ) , ) ;
                                }
                                n_.prefix_dec();
                            }
                        }
                        return {
                            let __v: Value<std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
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
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_ostream_iterator_int_ ( this: LvalueRef<Const<Self>> , first_ : ParameterObject<RandomAccessIterator<i32> > , last_ : ParameterObject<RandomAccessIterator<i32> > , mut result_ : std_ostream_iterator_int__char__std_char_traits_char__ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___{
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (__tmp_9.as_pointer()),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        (((last_).clone()).bind_rvalue(),)
                    )
                );
                __copy_or_move_63(
                    ParameterObject::bind(__tmp_9.as_pointer()),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    (result_).clone(),
                )
            });
        };
    }    pub fn operator_call_2_class_std_vector_int__ref_class_std_ostream_iterator_int_ ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, mut result_ : std_ostream_iterator_int__char__std_char_traits_char__ , ) -> std_ranges_in_out_result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ostream_iterator_int__char__std_char_traits_char___{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return ({
                temporary!(
                    __tmp_11,
                    std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
                        __tmp_11.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                temporary!(
                    __tmp_12,
                    std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                        LvalueRef::bind(end_15.with(|v| v.as_pointer())),
                        __tmp_12.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    )
                );
                std_ranges___copy_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class_std_ostream_iterator_int_ ( LvalueRef::bind((( this ) ).clone()) , ParameterObject::bind(__tmp_11.as_pointer()) , ParameterObject::bind(__tmp_12.as_pointer()) , (result_ ).clone() , )
            });
        };
    }
}
libcc2rs::shared_static!(
    pub static copy_64: Value<std_ranges___copy_fn> =
        Rc::new(RefCell::new(<std_ranges___copy_fn>::default()));
);
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___find_if_fn {}
impl std_ranges___find_if_fn {
    pub fn operator_call_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_27_31__ ( this: LvalueRef<Const<Self>> , first_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , last_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , pred_ : Ptr<FnPtr<fn(i32 ,) -> bool >> , proj_ : std_identity , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_{
        let this = this.const_cast();
        let first_ : Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >  = Rc::new(RefCell::new(first_)) ;
        let last_ : Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >  = Rc::new(RefCell::new(last_)) ;
        let pred_: Value<Ptr<FnPtr<fn(i32) -> bool>>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while {
            temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                operator_eq_65(
                    LvalueRef::bind(first_.as_pointer()),
                    LvalueRef::bind(last_.as_pointer()),
                )
            })) && (!(({
                __invoke_43 ( LvalueRef ::bind ( pred_ .as_pointer() ) , RvalueRef ::bind ( (( { temporary!(__tmp_13 = Rc::new(RefCell::new(( { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_deref ( LvalueRef::bind(first_ .as_pointer() ) , ) } ) ))); __invoke_42 ( LvalueRef ::bind ( proj_ .as_pointer() ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) ).as_pointer() ) , )
            }) as bool))
        } {
            std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(first_ .as_pointer() ) , ) ;
        }
        return (*first_.borrow()).clone();
    }
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_61_29__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        pred_: Ptr<FnPtr<fn(i32) -> bool>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<Ptr<FnPtr<fn(i32) -> bool>>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        )) && (!(({
            __invoke_48(
                LvalueRef::bind(pred_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_47(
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
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_64_15__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        pred_: Ptr<FnPtr<fn(i32) -> bool>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<Ptr<FnPtr<fn(i32) -> bool>>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        )) && (!(({
            __invoke_51(
                LvalueRef::bind(pred_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_47(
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
}
libcc2rs::shared_static!(
    pub static find_if_66: Value<std_ranges___find_if_fn> =
        Rc::new(RefCell::new(<std_ranges___find_if_fn>::default()));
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_67(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_68(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_69(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_70(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_71(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_72(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_73(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_74(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_75(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_76(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    delimiter_: Ptr<i8>,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream>, mut delimiter: Ptr<i8>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, delimiter_).write((delimiter).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_14 = { (value.read()) };
            this.with(|__s| __s.stream_.clone())
                .with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
        };
        if !((this.with(|__s| __s.delimiter_.clone())).is_null()) {
            {
                let mut __tmp_15 = { this.with(|__s| __s.delimiter_.clone()) };
                let __bytes = (__tmp_15).to_c_u8_bytes();
                this.with(|__s| __s.stream_.clone())
                    .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ostream_iterator_int__char__std_char_traits_char__ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_int_ {}
impl std___cpp2rust_key_of_set_int_ {
    pub fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = this.with(|__s| __s.__node_.clone());
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = this.with(|__s| __s.__allocator_.clone());
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        ({
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(taken.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.__node_.clone())).is_null()) {
            ({
                __cpp2rust_delete_70(
                    LvalueRef::bind(this.with(|__s| __s.__allocator_.clone())),
                    this.with(|__s| __s.__node_.clone()),
                )
            });
        }
        {
            let __p = this.with(|__s| __s.__allocator_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_tree_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_int_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.previous.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_2(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_16: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_16 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    ({ (*values.upgrade().deref()).begin() }),
                    ({ (*values.upgrade().deref()).end() }),
                )
            })
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            });
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_71(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.end_.clone()), next).write(this.with(|__s| __s.end_.clone()));
        field!(this.with(|__s| __s.end_.clone()), previous)
            .write(this.with(|__s| __s.end_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_68(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.end_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_tree_node_int_>) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_int_> for std___cpp2rust_tree_link {
    fn downcast(__p: Ptr<std___cpp2rust_tree_link>) -> Ptr<std___cpp2rust_tree_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                std___cpp2rust_tree_node_int_,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_tree_next_77(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_78(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_79(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_80(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_79((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_81(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_79((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_82(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_80((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_81((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_81((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_80((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_77(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_77(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_eq_83(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_72 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_70 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_73 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_17: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_17 = Rc::new(RefCell::new(( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_83 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_17.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_78 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_82 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_18: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_18, ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_18.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) , ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) ;
first . prefix_inc () ;
} } fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_67 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_69 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_76 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_74 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_75 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub  fn constructor_2_1(this: Ptr<Self>, _a0: Tag<()> , args: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>, ) { let args = args.const_cast(); let _a0 : Value<Tag<()> >  = Rc::new(RefCell::new(_a0)) ;
field!(this, value).write(Ptr::alloc( ((*args.upgrade().deref()) ).clone() ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { #[offset(0)] #[byte_size(8)] pub value : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > , }
impl std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { value : Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<std___cpp2rust_list_iterator_int__false_>,
}
impl std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
    fn default() -> Self {
        {
            std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ {
                value: Ptr::<std___cpp2rust_list_iterator_int__false_>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    pub _M_payload: std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__,
    #[offset(8)]
    pub _M_engaged: bool,
}
impl std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ {
    fn default() -> Self {
        {
            std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ { _M_payload : <std___cpp2rust_optional_storage_std___cpp2rust_list_iterator_int__false__ >::default() , _M_engaged : false , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , }
impl std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return this .with(|__s| __s . _M_payload . _M_engaged ) ;
} pub fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . _M_payload . _M_payload . value .clone()) ) ;
} pub fn _M_reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . _M_payload . _M_payload . value .clone()) .delete() ;
field!(field!(field!(this , _M_payload), _M_payload), value) .write( Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_>::null() ) ;
field!(field!(this , _M_payload), _M_engaged) .write( false ) ;
} }
impl Destructible for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . _M_payload . _M_payload . value .clone()) .delete() ;
} }
impl Default for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(16)]
    pub _M_payload: std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__,
}
impl std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s._M_payload._M_payload.value.clone())
            .delete();
        field!(field!(field!(this, _M_payload), _M_payload), value)
            .write(Ptr::<std___cpp2rust_list_iterator_int__false_>::null());
        field!(field!(this, _M_payload), _M_engaged).write(false);
    }
}
impl Destructible for std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s._M_payload._M_payload.value.clone())
            .delete();
    }
}
impl Default for std__Optional_base_std___cpp2rust_list_iterator_int__false__ {
    fn default() -> Self {
        {
            std__Optional_base_std___cpp2rust_list_iterator_int__false__ { _M_payload : <std___cpp2rust_optional_payload_std___cpp2rust_list_iterator_int__false__ >::default() , }
        }
    }
}
libcc2rs::shared_static!(
    pub static __is_span_84: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_span_85: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            {
                return (x * x);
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
            {
                return (x > 1);
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> f64>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> f64>::new(|mut x: i32| -> f64 {
            {
                return ((x as f64) + 0.5_f64);
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> f64>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> f64>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> f64>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    #[offset(0)]
    #[byte_size(4)]
    pub _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> bool>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, _M_value));
    }
}
impl CopyAssignable for std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        that_: LvalueRef<Const<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__>>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__> {
        let this = this.as_pointer();
        let that_ = that_.const_cast();
        const _: () = assert!(true, "is_nothrow_copy_constructible_v<_Tp>");;
        if (this != ((that_).clone())) {
            ({
                construct_at_86 ( (field_ptr!(this , _M_value) ) , LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_13 ( LvalueRef::bind((that_ ).clone()) , ) } ) ).const_cast() ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ {
    fn move_assign(
        this: LvalueRef<Self>,
        that_: RvalueRef<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__>,
    ) -> LvalueRef<std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__> {
        let this = this.as_pointer();
        let that_ = that_.as_pointer();
        const _: () = assert!(true, "is_nothrow_move_constructible_v<_Tp>");;
        if (this != ((that_).clone())) {
            ({
                construct_at_87 ( (field_ptr!(this , _M_value) ) , RvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_12 ( LvalueRef::bind((that_ ).clone()) , ) } ) ).as_pointer() ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
            {
                return ((x % 2) == 0);
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            {
                return (x * x);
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
pub fn operator_eq_88(
    x_: LvalueRef<Const<std_ranges_basic_istream_view_int__char___Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let x_ = x_.const_cast();
    return ({
        std_ranges_basic_istream_view_int__char___Iterator::_M_at_end(LvalueRef::bind((x_).clone()))
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
struct std_ranges_basic_istream_view_int__char___Iterator {
    #[offset(0)]
    #[byte_size(8)]
    _M_parent: Ptr<std_ranges_basic_istream_view_int__char__std_char_traits_char__>,
}
impl std_ranges_basic_istream_view_int__char___Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut parent_: Ptr<std_ranges_basic_istream_view_int__char__std_char_traits_char__>,
    ) {
        field!(this, _M_parent).write((parent_).clone());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_basic_istream_view_int__char___Iterator>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, _M_parent).write({ (*_a0.upgrade().deref())._M_parent.clone() });
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_basic_istream_view_int__char___Iterator> {
        let this = this.as_pointer();
        match (this
            .with(|__s| __s._M_parent.clone())
            .with(|__s| __s._M_stream.clone()),)
        {
            (tmp_19_,) => {
                field!(this.with(|__s| __s._M_parent.clone()), _M_object).with_mut(|__b0| {
                    tmp_19_.with_mut(|__v: &mut Stream| __v.extract(__b0));
                })
            }
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            this.with(|__s| __s._M_parent.clone()),
            _M_object
        ));
    }
    fn _M_at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (*this
            .with(|__s| __s._M_parent.clone())
            .with(|__s| __s._M_stream.clone())
            .upgrade()
            .deref())
        .is_failed();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_basic_istream_view_int__char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___,
    #[offset(0)]
    #[byte_size(8)]
    _M_stream: Ptr<Stream>,
    #[offset(8)]
    _M_object: i32,
}
impl
    Upcast<
        std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___,
    > for std_ranges_basic_istream_view_int__char__std_char_traits_char__
{
    fn upcast(
        __p: Ptr<std_ranges_basic_istream_view_int__char__std_char_traits_char__>,
    ) -> Ptr<
        std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___,
    > {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_basic_istream_view_int__char__std_char_traits_char__>
    for std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___
{
    fn downcast(
        __p: Ptr< std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___ >,
    ) -> Ptr<std_ranges_basic_istream_view_int__char__std_char_traits_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_basic_istream_view_int__char__std_char_traits_char__>(
                offset_of_field!(
                    std_ranges_basic_istream_view_int__char__std_char_traits_char__,
                    __base
                ),
            )
        })
    }
}
impl std_ranges_basic_istream_view_int__char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>, stream_: LvalueRef<Stream>) {
        let stream_ = stream_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_basic_istream_view_int__char__std_char_traits_char___ >::default() );
        field!(this, _M_stream).write(((stream_).clone()));
        field!(this, _M_object).write(0_i32);
    }
    pub fn begin(this: LvalueRef<Self>) -> std_ranges_basic_istream_view_int__char___Iterator {
        let this = this.as_pointer();
        match (this.with(|__s| __s._M_stream.clone()),) {
            (tmp_20_,) => field!(this, _M_object).with_mut(|__b0| {
                tmp_20_.with_mut(|__v: &mut Stream| __v.extract(__b0));
            }),
        };
        return {
            let __v: Value<std_ranges_basic_istream_view_int__char___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_basic_istream_view_int__char___Iterator::constructor_1(
                __v.as_pointer(),
                (this).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = this.const_cast();
        return default_sentinel_0.with(|rc| *rc.borrow());
    }
}
pub fn operator_eq_89(
    x_: LvalueRef<Const<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let x_ = x_.const_cast();
    return ({
        std_ranges_basic_istream_view_std_basic_string_char___char___Iterator::_M_at_end(
            LvalueRef::bind((x_).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
struct std_ranges_basic_istream_view_std_basic_string_char___char___Iterator { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > , }
impl std_ranges_basic_istream_view_std_basic_string_char___char___Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut parent_: Ptr< std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ >,
    ) {
        field!(this, _M_parent).write((parent_).clone());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, _M_parent).write({ (*_a0.upgrade().deref())._M_parent.clone() });
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator> {
        let this = this.as_pointer();
        match (
            this.with(|__s| __s._M_parent.clone())
                .with(|__s| __s._M_stream.clone()),
            field_ref!(this.with(|__s| __s._M_parent.clone()), _M_object).as_pointer(),
        ) {
            (tmp_21_, tmp_22_) => tmp_22_.with_mut(|__b0| {
                tmp_21_.with_mut(|__v: &mut Stream| __v.extract_string(__b0));
            }),
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(this.with(|__s| __s._M_parent.clone()), _M_object).as_pointer(),
        );
    }
    fn _M_at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (*this
            .with(|__s| __s._M_parent.clone())
            .with(|__s| __s._M_stream.clone())
            .upgrade()
            .deref())
        .is_failed();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ , #[offset(0)] #[byte_size(8)] _M_stream : Ptr<Stream> , #[offset(8)] #[byte_size(32)] _M_object : Vec<i8> , }
impl Upcast<std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___> for std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ {  fn upcast(__p: Ptr< std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > ) -> Ptr< std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__> for std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ > ) -> Ptr< std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__>(offset_of_field!(std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__, __base))) } }
impl std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ { pub  fn constructor_1(this: Ptr<Self>, stream_: LvalueRef<Stream >, ) { let stream_ = stream_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char___ >::default() ); field!(this, _M_stream).write(((stream_ ).clone()) ); field!(this, _M_object).write(vec![0] ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_basic_istream_view_std_basic_string_char___char___Iterator { let this = this.as_pointer(); match (this .with(|__s| __s . _M_stream .clone()) ,) { (tmp_23_,) => { field!(this , _M_object).with_mut(|__b0| {tmp_23_.with_mut(|__v: &mut Stream| __v.extract_string(__b0));}) } } ;
return { let __v: Value<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_basic_istream_view_std_basic_string_char___char___Iterator::constructor_1(__v.as_pointer(), (this ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end ( this: LvalueRef<Const<Self>> , ) -> std_default_sentinel_t { let this = this.const_cast(); return default_sentinel_0 .with(|rc| *rc.borrow()) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_stream).write({ (*_a0.upgrade().deref()) . _M_stream .clone() } ); field!(this, _M_object).write(field!(_a0, _M_object).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call_1_char_struct_std_char_traits_char_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ >,
        e_: LvalueRef<Stream>,
    ) {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::constructor_1(__return.clone(), LvalueRef::bind((e_ ).clone() )) ;
        return;
    }
}
libcc2rs::shared_static!(
    pub static istream_90 : Value<std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(<std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() )) ;
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int______0_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3_____0_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char______0_
{}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ { pub fn operator_call_2_class_std_set_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_set_int__std_less_int___std_allocator_int__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_24: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_ranges_views__Transform :: operator_call_1_class_std_set_int__ref_const_class__lambda_at_ranges_views_cpp_26_34__ref ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ { pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34__ ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ > , r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_25: Value<std_ranges_views__Filter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Filter :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___const_class__lambda_at_ranges_views_cpp_27_31__ref ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(<std_ranges_views__Filter >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ >::default() );
        field!(this, _M_arg).write((arg_.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ , #[offset(0)] pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {
    pub fn operator_call_2_struct_std_array_int__3__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Box<[i32]>>,
    ) -> std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_26: Value<std_ranges_views__Drop > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_ranges_views__Drop::operator_call_1_struct_std_array_int__3__ref_long(
                    LvalueRef::bind(temporary!(
                        __tmp_26 = Rc::new(RefCell::new(<std_ranges_views__Drop>::default()))
                    )),
                    LvalueRef::bind((r_).clone()),
                    (this.with(|__s| __s._M_arg) as i64),
                )
            })
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >::default() );
        field!(this, _M_arg).write((arg_.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ , #[offset(0)] pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn operator_call_2_int__ref_arr3arr(
        this: LvalueRef<Const<Self>>,
        r_: Ptr<i32>,
    ) -> std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
        let this = this.const_cast();
        return {
            temporary!(__tmp_27: Value<std_ranges_views__Take > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_ranges_views__Take::operator_call_1_int__ref_arr3arr_long(
                    LvalueRef::bind(temporary!(
                        __tmp_27 = Rc::new(RefCell::new(<std_ranges_views__Take>::default()))
                    )),
                    (r_).clone(),
                    (this.with(|__s| __s._M_arg) as i64),
                )
            })
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> f64 > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> f64 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_28: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_ranges_views__Transform :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_41_30__ref ( LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ , #[offset(0)] #[byte_size(4)] pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ > , r_: LvalueRef<CxxVector<i32> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_29: Value<std_ranges_views__Filter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Filter :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_61_29__ref ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(<std_ranges_views__Filter >::default() )))) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .copy_from() ); } }
libcc2rs::shared_static!(
    pub static _S_has_simple_call_op_97: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ > , r_: LvalueRef<CxxVector<i32> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_30: Value<std_ranges_views__Filter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Filter :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_64_15__ref ( LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(<std_ranges_views__Filter >::default() )))) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .copy_from() ); } }
libcc2rs::shared_static!(
    pub static _S_has_simple_call_op_98: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___> for std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ { pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15__ ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > , r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_31: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Transform :: operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___const_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} pub fn operator_call_2_class_std_vector_int_ ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > , r_: RvalueRef<CxxVector<i32> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_32: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Transform :: operator_call_1_class_std_vector_int__const_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { pub  fn constructor_1_1(this: Ptr<Self>, lhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ >, rhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >, ) { let lhs_ = lhs_.as_pointer(); let rhs_ = rhs_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ >::default() ); field!(this, _M_lhs).write(((*lhs_.upgrade().deref()) ).clone() ); field!(this, _M_rhs).write(((*rhs_.upgrade().deref()) ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ , #[offset(0)] #[byte_size(1)] pub _M_lhs : std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ , #[offset(1)] #[byte_size(1)] pub _M_rhs : std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____> for std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____ > ) -> Ptr< std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___>(offset_of_field!(std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___, __base))) } }
impl std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > , r_: LvalueRef<CxxVector<i32> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_33: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_33, std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(field_ptr!(this , _M_lhs) ) , __tmp_33.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) ); std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15__ ( LvalueRef::bind(field_ptr!(this , _M_rhs) ) , __return.clone() , RvalueRef ::bind ( __tmp_33.as_pointer() ) , ) } ) } ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13____
{}pub fn operator_bitor_100 ( r_: LvalueRef<std_set_int__std_less_int___std_allocator_int__ >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return ({
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ :: operator_call_2_class_std_set_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    });
}
pub fn operator_bitor_101(
    __return: Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34__ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_102(
    r_: LvalueRef<std_list_int__std_allocator_int__>,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) -> std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return ({
        std_ranges_views__Reverse::operator_call_1_class_std_list_int__ref(
            LvalueRef::bind((self__).clone()),
            LvalueRef::bind((r_).clone()),
        )
    });
}
pub fn operator_bitor_103(
    r_: LvalueRef<Box<[i32]>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_>,
) -> std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return ({
        std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ :: operator_call_2_struct_std_array_int__3__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    });
}
pub fn operator_bitor_104(
    r_: Ptr<i32>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) -> std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
    let self__ = self__.as_pointer();
    return ({
        std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_int__ref_arr3arr ( LvalueRef::bind((self__ ).clone()) , (r_ ).clone() , )
    });
}pub fn operator_bitor_105 ( r_: LvalueRef<Vec<i8> >, self__: LvalueRef<Const<std_ranges_views__Reverse >>, ) -> std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return ({
        std_ranges_views__Reverse::operator_call_1_class_std_basic_string_char__ref(
            LvalueRef::bind((self__).clone()),
            LvalueRef::bind((r_).clone()),
        )
    });
}pub fn operator_bitor_106 ( r_: LvalueRef<CxxVector<i32> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return ({
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    });
}
pub fn operator_bitor_107(
    __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >,
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_108(
    __return: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ >,
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_109(
    __return: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >,
    r_: RvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ :: operator_call_2_class_std_vector_int_ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}pub fn operator_bitor_110 ( lhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ >, rhs_: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ >, ) -> std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___{
    let lhs_ = lhs_.as_pointer();
    let rhs_ = rhs_.as_pointer();
    return {
        let __v: Value<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___::constructor_1_1(__v.as_pointer(), RvalueRef::bind((lhs_ ).clone() ), RvalueRef::bind((rhs_ ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub fn operator_call_1_class__lambda_at_ranges_views_cpp_27_31_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class__lambda_at_ranges_views_cpp_61_29_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class__lambda_at_ranges_views_cpp_64_15__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__::constructor_1_1(__v.as_pointer(), 0 , LvalueRef::bind((args_ ).clone() )) ;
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
    pub fn operator_call_1_class__lambda_at_ranges_views_cpp_26_34_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class__lambda_at_ranges_views_cpp_41_30_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> f64 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class__lambda_at_ranges_views_cpp_65_13__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__::constructor_1_1(__v.as_pointer(), 0 , LvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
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
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    pub fn constructor_1_1(
        this: Ptr<Self>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ >::default() );
        field!(this, _M_r).write(((t_).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ , #[offset(0)] #[byte_size(8)] _M_r : Ptr< std_set_int__std_less_int___std_allocator_int__ > , }
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____> for std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ {  fn upcast(__p: Ptr< std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ > ) -> Ptr< std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___> for std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int____ > ) -> Ptr< std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___>(offset_of_field!(std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___, __base))) } }
impl std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        return ({
            std_ranges___access__Begin::operator_call_2_class_std_set_int__ref(
                LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        return ({
            std_ranges___access__End::operator_call_2_class_std_set_int__ref(
                LvalueRef::bind(end_15.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
}
impl std_ranges_ref_view_std_list_int__std_allocator_int___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<std_list_int__std_allocator_int__>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____ >::default() );
        field!(this, _M_r).write(((t_).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_list_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<std_list_int__std_allocator_int__>,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____>
    for std_ranges_ref_view_std_list_int__std_allocator_int___
{
    fn upcast(
        __p: Ptr<std_ranges_ref_view_std_list_int__std_allocator_int___>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_ref_view_std_list_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_ranges_ref_view_std_list_int__std_allocator_int____>,
    ) -> Ptr<std_ranges_ref_view_std_list_int__std_allocator_int___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_ref_view_std_list_int__std_allocator_int___>(
                offset_of_field!(
                    std_ranges_ref_view_std_list_int__std_allocator_int___,
                    __base
                ),
            )
        })
    }
}
impl std_ranges_ref_view_std_list_int__std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        return ({
            std_ranges___access__Begin::operator_call_2_class_std_list_int__ref(
                LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.const_cast();
        return ({
            std_ranges___access__End::operator_call_2_class_std_list_int__ref(
                LvalueRef::bind(end_15.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
}
impl std_ranges_ref_view_std_array_int__3__ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<Box<[i32]>>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___>::default());
        field!(this, _M_r).write(((t_).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_array_int__3__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<Box<[i32]>>,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___>
    for std_ranges_ref_view_std_array_int__3__
{
    fn upcast(
        __p: Ptr<std_ranges_ref_view_std_array_int__3__>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_ref_view_std_array_int__3__>
    for std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_ranges_ref_view_std_array_int__3___>,
    ) -> Ptr<std_ranges_ref_view_std_array_int__3__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_ref_view_std_array_int__3__>(offset_of_field!(
                std_ranges_ref_view_std_array_int__3__,
                __base
            ))
        })
    }
}
impl std_ranges_ref_view_std_array_int__3__ {
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_ranges___access__Begin::operator_call_2_struct_std_array_int__3__ref(
                LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_ranges___access__End::operator_call_2_struct_std_array_int__3__ref(
                LvalueRef::bind(end_15.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ({
            std_ranges___access__Size::operator_call_2_struct_std_array_int__3__ref(
                LvalueRef::bind(size_16.with(|v| v.as_pointer())),
                LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
            )
        });
    }
}
impl std_ranges_ref_view_intarr3arr_ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: Ptr<i32>) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_ref_view_intarr3arr__>::default());
        field!(this, _M_r).write((t_.to_array(3)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_intarr3arr_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_ref_view_intarr3arr__,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<Box<[i32]>>,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_intarr3arr__>
    for std_ranges_ref_view_intarr3arr_
{
    fn upcast(
        __p: Ptr<std_ranges_ref_view_intarr3arr_>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_ref_view_intarr3arr__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_ref_view_intarr3arr_>
    for std_ranges_view_interface_std_ranges_ref_view_intarr3arr__
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_ranges_ref_view_intarr3arr__>,
    ) -> Ptr<std_ranges_ref_view_intarr3arr_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_ref_view_intarr3arr_>(offset_of_field!(
                std_ranges_ref_view_intarr3arr_,
                __base
            ))
        })
    }
}
impl std_ranges_ref_view_intarr3arr_ {
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_ranges___access__Begin::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
                this.with(|__s| __s._M_r.clone()).decay(),
            )
        });
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_ranges___access__End::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(end_15.with(|v| v.as_pointer())),
                this.with(|__s| __s._M_r.clone()).decay(),
            )
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ({
            std_ranges___access__Size::operator_call_2_int__ref_arr3arr(
                LvalueRef::bind(size_16.with(|v| v.as_pointer())),
                this.with(|__s| __s._M_r.clone()).decay(),
            )
        });
    }
}
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<Vec<i8>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        field!(this, _M_r).write(((t_).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(0)] #[byte_size(8)] _M_r : Ptr< Vec<i8> > , }
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(end_15.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
        );
        return;
    }
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() );
        field!(this, _M_r).write(((t_).clone()));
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
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____>
    for std_ranges_ref_view_std_vector_int__std_allocator_int___
{
    fn upcast(
        __p: Ptr<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_ref_view_std_vector_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    fn downcast(
        __p: Ptr<
            std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        >,
    ) -> Ptr<std_ranges_ref_view_std_vector_int__std_allocator_int___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_ref_view_std_vector_int__std_allocator_int___>(
                offset_of_field!(
                    std_ranges_ref_view_std_vector_int__std_allocator_int___,
                    __base
                ),
            )
        })
    }
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(end_15.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(this.with(|__s| __s._M_r.clone())),
        );
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std_ranges_owning_view_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base:
        std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____,
    #[offset(0)]
    #[byte_size(24)]
    _M_r: CxxVector<i32>,
}
impl Upcast<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____>
    for std_ranges_owning_view_std_vector_int__std_allocator_int___
{
    fn upcast(
        __p: Ptr<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_owning_view_std_vector_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____
{
    fn downcast(
        __p: Ptr<
            std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____,
        >,
    ) -> Ptr<std_ranges_owning_view_std_vector_int__std_allocator_int___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_owning_view_std_vector_int__std_allocator_int___>(
                offset_of_field!(
                    std_ranges_owning_view_std_vector_int__std_allocator_int___,
                    __base
                ),
            )
        })
    }
}
impl std_ranges_owning_view_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ >::default() );
        CxxVector::construct((field_ptr!(this, _M_r)), ());
    }
    pub fn constructor_2(this: Ptr<Self>, t_: RvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_owning_view_std_vector_int__std_allocator_int____ >::default() );
        CxxVector::construct((field_ptr!(this, _M_r)), (((t_).clone()).bind_rvalue(),));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_owning_view_std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        CxxVector::construct(
            (field_ptr!(this, _M_r)),
            ((field_ptr!(_a0, _M_r)).bind_rvalue(),),
        );
    }
    pub fn begin_9(this: LvalueRef<Self>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.as_pointer();
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, _M_r)),
        );
        return;
    }
    pub fn end_10(this: LvalueRef<Self>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.as_pointer();
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(end_15.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, _M_r)),
        );
        return;
    }
    pub fn begin_11(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(begin_14.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, _M_r)),
        );
        return;
    }
    pub fn end_12(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(end_15.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field_ptr!(this, _M_r)),
        );
        return;
    }
    pub fn size_15(this: LvalueRef<Self>) -> usize {
        let this = this.as_pointer();
        return ({
            std_ranges___access__Size::operator_call_2_class_std_vector_int__ref(
                LvalueRef::bind(size_16.with(|v| v.as_pointer())),
                LvalueRef::bind(field_ptr!(this, _M_r)),
            )
        });
    }
    pub fn size_16(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ({
            std_ranges___access__Size::operator_call_2_const_class_std_vector_int__ref(
                LvalueRef::bind(size_16.with(|v| v.as_pointer())),
                LvalueRef::bind(field_ptr!(this, _M_r)),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , }
impl Upcast<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ {  fn upcast(__p: Ptr< std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > ) -> Ptr< std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ {  fn downcast(__p: Ptr< std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > ) -> Ptr< std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__>(offset_of_field!(std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__, __base))) } }
impl std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() ); ( { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) } ) ;
} pub fn operator_deref_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ).as_pointer() ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if ( ((other_ ).clone()) != this ) { ( { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > { let this = this.as_pointer(); let other_ = other_.as_pointer(); ( { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ;
( { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ { __base : <std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std__Optional_base_std___cpp2rust_list_iterator_int__false__,
}
impl Upcast<std__Optional_base_std___cpp2rust_list_iterator_int__false__>
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    fn upcast(
        __p: Ptr<
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
        >,
    ) -> Ptr<std__Optional_base_std___cpp2rust_list_iterator_int__false__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>
    for std__Optional_base_std___cpp2rust_list_iterator_int__false__
{
    fn downcast(
        __p: Ptr<std__Optional_base_std___cpp2rust_list_iterator_int__false__>,
    ) -> Ptr<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>(offset_of_field!(std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__, __base)))
    }
}
impl std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ >>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base)
            .write(<std__Optional_base_std___cpp2rust_list_iterator_int__false__>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other_: RvalueRef<
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
        >,
    ) {
        let other_ = other_.as_pointer();
        field!(this, __base)
            .write(<std__Optional_base_std___cpp2rust_list_iterator_int__false__>::default());
        ({
            std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(LvalueRef::bind(
                field_ptr!(other_, __base),
            ))
        });
    }
}
impl CopyAssignable
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ >>,
    ) -> LvalueRef<
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
    > {
        let this = this.as_pointer();
        let other_ = other_.const_cast();
        if (((other_).clone()) != this) {
            ({
                std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other_: RvalueRef<
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
        >,
    ) -> LvalueRef<
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
    > {
        let this = this.as_pointer();
        let other_ = other_.as_pointer();
        ({
            std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(LvalueRef::bind(
                field_ptr!(this, __base),
            ))
        });
        ({
            std__Optional_base_std___cpp2rust_list_iterator_int__false__::_M_reset(LvalueRef::bind(
                field_ptr!(other_, __base),
            ))
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default
    for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    fn default() -> Self {
        {
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ {
                __base: <std__Optional_base_std___cpp2rust_list_iterator_int__false__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { #[offset(0)] #[byte_size(16)] pub __base : std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ , }
impl Upcast<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ {  fn upcast(__p: Ptr< std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ > ) -> Ptr< std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ {  fn downcast(__p: Ptr< std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > ) -> Ptr< std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___>(offset_of_field!(std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___, __base))) } }
impl Upcast<std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__> for std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ {  fn upcast(__p: Ptr< std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ > ) -> Ptr< std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ {  fn downcast(__p: Ptr< std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > ) -> Ptr< std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__>(offset_of_field!(std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__, __base)).derived_ptr::<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___>(offset_of_field!(std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___, __base))) } }
impl std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { pub fn _M_has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ( { std__Optional_base_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::_M_is_engaged ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) } ) ;
} pub fn _M_get ( this: LvalueRef<Const<Self>> , _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = this.const_cast(); let _a0 = _a0.const_cast(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return ((*(( { std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ :: operator_deref_9 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) } ) ).const_cast().upgrade().deref()) ).clone() ;
} pub fn _M_set ( this: LvalueRef<Self> , _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >>, it_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>, ) { let this = this.as_pointer(); let _a0 = _a0.const_cast(); let it_ = it_.const_cast(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } ( { construct_at_111 ( (field_ptr!(field_ptr!(field_ptr!(field_ptr!(this , __base) , __base) , _M_payload) , _M_payload) ) , LvalueRef ::bind ( Tag::new() ) , LvalueRef ::bind ( (it_ ).clone() ) , ) } ) ;
field!(field!(field!(field!(this , __base), __base), _M_payload), _M_engaged) .write( true ) ;
} pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >>, ) { let _a0 = _a0.const_cast(); std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >, ) { let _a0 = _a0.as_pointer(); std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::constructor_3(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { __base : <std_ranges___detail___non_propagating_cache_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base:
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
}
impl Upcast<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    fn upcast(
        __p: Ptr< std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ >,
    ) -> Ptr<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    > for std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__
{
    fn downcast(
        __p: Ptr<
            std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__,
        >,
    ) -> Ptr<
        std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____>(offset_of_field!(std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____, __base)))
    }
}
impl Upcast<std__Optional_base_std___cpp2rust_list_iterator_int__false__>
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    fn upcast(
        __p: Ptr< std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ >,
    ) -> Ptr<std__Optional_base_std___cpp2rust_list_iterator_int__false__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl
    Downcast<
        std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    > for std__Optional_base_std___cpp2rust_list_iterator_int__false__
{
    fn downcast(
        __p: Ptr<std__Optional_base_std___cpp2rust_list_iterator_int__false__>,
    ) -> Ptr<
        std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__>(offset_of_field!(std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__, __base)).derived_ptr::<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____>(offset_of_field!(std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____, __base)))
    }
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ >>,
    ) {
        let _a0 = _a0.const_cast();
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__::constructor_3(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____
{
    fn default() -> Self {
        {
            std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int____ { __base : <std_ranges___detail___non_propagating_cache_std___cpp2rust_list_iterator_int__false__ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
    #[offset(0)]
    _M_offset: isize,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
    fn default() -> Self {
        {
            std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___ {
                _M_offset: (-1_i32 as isize),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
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
        field!(this, _M_offset).write((-1_i32 as i64));
        assign!(*this = RvalueRef(other_));
    }
    pub fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s._M_offset) >= 0_i64);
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
            temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __n: Value<isize> =
                    Rc::new(RefCell::new((this.with(|__s| __s._M_offset) as isize)));
                Addition::addition((__return.clone()), (temporary!(__tmp_34, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_34.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())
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
            temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = ( ( match (temporary!(__tmp_36, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_36.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) ),) { (tmp_35_,) => { {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((it_ ).clone()).bind_lvalue_const(), ((tmp_35_ ).clone()).bind_lvalue_const()); __r.as_pointer().read()} } } ) as i64 ) ;
            field!(this, _M_offset).write(__rhs)
        };
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); let other_ = other_.as_pointer(); field!(this , _M_offset) .write( other_.with(|__s| __s . _M_offset ) ) ;
field!(other_, _M_offset) .write( ( - 1_i32 as i64 ) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___
{}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
{ { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____
{}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
{ return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub fn operator_eq_112(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        operator_eq_65(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
struct std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ , #[offset(0)] #[byte_size(16)] _M_current : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , #[offset(16)] #[byte_size(8)] _M_parent : Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ > , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > ) -> Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ {  fn downcast(__p: Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ > ) -> Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator>(offset_of_field!(std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator, __base))) } }
impl std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ > , mut current_: std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ , ) { field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() ); field!(this, _M_current).write((current_ ).clone() ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return ( { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > { let this = this.as_pointer(); MoveAssignable::move_assign((field_ptr!(this , _M_current) ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_ranges___find_if_fn :: operator_call_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_27_31__ ( LvalueRef::bind(find_if_66.with(|v| v.as_pointer()) ) , { ((*(( { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()  } , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_base) ) , ) } ) , ( { ref_113 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { fn default() -> Self { { std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { __base : <std_ranges___detail___filter_view_iter_cat_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() , _M_current : <std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >::default() , _M_parent : Ptr::<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , #[offset(0)] #[byte_size(1)] _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ , #[offset(8)] #[byte_size(16)] _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___> for std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ > ) -> Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ > ) -> Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__>(offset_of_field!(std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__, __base))) } }
impl std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ , pred_: FnPtr<fn(i32 ,) -> bool > , ) { let pred_ : Value<FnPtr<fn(i32 ,) -> bool > >  = Rc::new(RefCell::new(pred_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__::constructor_3(field_ptr!(this, _M_pred), RvalueRef::bind(pred_ .as_pointer() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { let this = this.as_pointer(); if ( { std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::_M_has_value ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) } ) { return { let __v: Value<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ( { std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } let it_ : Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > = Rc::new(RefCell::new(( { std_ranges___find_if_fn :: operator_call_1_struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34____Iterator_false__struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_27_31__ ( LvalueRef::bind(find_if_66.with(|v| v.as_pointer()) ) , ( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) , ( { ref_113 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_27_31__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } ) )) ;
;
;
( { std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::_M_set ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , LvalueRef ::bind ( it_ .as_pointer() ) , ) } ) ;
return { let __v: Value<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , { ((*it_.borrow()) ).clone()  }) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator { let this = this.as_pointer(); { return { let __v: Value<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(_a0.with(|__s| __s . __base ) ); field!(this, _M_base).write(_a0.with(|__s| __s . _M_base .clone()) ); field!(this, _M_pred).write(_a0.with(|__s| __s . _M_pred .clone()) ); std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::constructor_2(field_ptr!(this, _M_cached_begin), LvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pred).write({ (*_a0.upgrade().deref()) . _M_pred .clone() } ); std_ranges___detail__CachedPosition_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
pub fn operator_eq_19(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >>,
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
struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ > , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > ) -> Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ {  fn downcast(__p: Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ > ) -> Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator, __base))) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > { let this = this.as_pointer(); { temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((field_ptr!(this , _M_current) ).bind_lvalue(), (temporary!(__tmp_37, ( { temporary!(__tmp_38, Constructor::construct((__tmp_38.as_pointer()), ((PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ).bind_rvalue(),)) ); temporary!(__tmp_39, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_39.as_pointer() , LvalueRef ::bind ( field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_61_29__ ( LvalueRef::bind(find_if_66.with(|v| v.as_pointer()) ) , __tmp_37.as_pointer() , ParameterObject::bind(__tmp_38.as_pointer()) , ParameterObject::bind(__tmp_39.as_pointer()) , ( { ref_114 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } ) )).bind_rvalue()).as_pointer() } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(8)] #[byte_size(4)] _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ , #[offset(16)] #[byte_size(8)] _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ > ) -> Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ > ) -> Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__, __base))) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , pred_: FnPtr<fn(i32 ,) -> bool > , ) { let pred_ : Value<FnPtr<fn(i32 ,) -> bool > >  = Rc::new(RefCell::new(pred_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__::constructor_3(field_ptr!(this, _M_pred), RvalueRef::bind(pred_ .as_pointer() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { let this = this.as_pointer(); if ( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) } ) { { temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_40, ( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , __tmp_40.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_, (RandomAccessIterator<i32> ), |it_| { temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_41, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_41.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); temporary!(__tmp_42, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_42.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_61_29__ ( LvalueRef::bind(find_if_66.with(|v| v.as_pointer()) ) , it_.clone() , ParameterObject::bind(__tmp_41.as_pointer()) , ParameterObject::bind(__tmp_42.as_pointer()) , ( { ref_114 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_61_29__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } )  }); ;
;
( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , LvalueRef ::bind ( it_ .as_pointer() ) , ) } ) ;
{ temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_43, Constructor::construct((__tmp_43.as_pointer()), ((it_ .as_pointer() ).bind_rvalue(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator { let this = this.as_pointer(); { { temporary!(__tmp_44: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_61_29____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_44, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_44.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pred).write({ (*_a0.upgrade().deref()) . _M_pred .clone() } ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
pub fn operator_eq_115(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator >>,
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
struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ > , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator > ) -> Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator> for std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ {  fn downcast(__p: Ptr< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ > ) -> Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator, __base))) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator > { let this = this.as_pointer(); { temporary!(__tmp_46: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((field_ptr!(this , _M_current) ).bind_lvalue(), (temporary!(__tmp_45, ( { temporary!(__tmp_46, Constructor::construct((__tmp_46.as_pointer()), ((PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ).bind_rvalue(),)) ); temporary!(__tmp_47, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_47.as_pointer() , LvalueRef ::bind ( field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_64_15__ ( LvalueRef::bind(find_if_66.with(|v| v.as_pointer()) ) , __tmp_45.as_pointer() , ParameterObject::bind(__tmp_46.as_pointer()) , ParameterObject::bind(__tmp_47.as_pointer()) , ( { ref_116 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } ) )).bind_rvalue()).as_pointer() } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ , #[offset(8)] #[byte_size(8)] _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___> for std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ {  fn upcast(__p: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ > ) -> Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__> for std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ > ) -> Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__>(offset_of_field!(std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__, __base))) } }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , pred_: FnPtr<fn(i32 ,) -> bool > , ) { let pred_ : Value<FnPtr<fn(i32 ,) -> bool > >  = Rc::new(RefCell::new(pred_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__::constructor_3(field_ptr!(this, _M_pred), RvalueRef::bind(pred_ .as_pointer() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { let this = this.as_pointer(); if ( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) } ) { { temporary!(__tmp_48: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_48, ( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , __tmp_48.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_, (RandomAccessIterator<i32> ), |it_| { temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_49, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_49.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); temporary!(__tmp_50, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_50.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_views_cpp_64_15__ ( LvalueRef::bind(find_if_66.with(|v| v.as_pointer()) ) , it_.clone() , ParameterObject::bind(__tmp_49.as_pointer()) , ParameterObject::bind(__tmp_50.as_pointer()) , ( { ref_116 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_64_15__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , ) } )  }); ;
;
( { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , LvalueRef ::bind ( it_ .as_pointer() ) , ) } ) ;
{ temporary!(__tmp_51: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_51, Constructor::construct((__tmp_51.as_pointer()), ((it_ .as_pointer() ).bind_rvalue(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator { let this = this.as_pointer(); { { temporary!(__tmp_52: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_52, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_52.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pred).write({ (*_a0.upgrade().deref()) . _M_pred .clone() } ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
libcc2rs::shared_static!(
    pub static _S_arity_117: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_118: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_set_int_____class__lambda_at_ranges_views_cpp_26_34___const_class__lambda_at_ranges_views_cpp_27_31__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let p_ = p_.const_cast();
        std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__::constructor_2(__return.clone(), { ((*r_.upgrade().deref()) ).clone()  }, { (*p_.upgrade().deref()) .copy_from()  }) ;
        return;
    }
    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_61_29__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ >,
        r_: LvalueRef<CxxVector<i32>>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let p_ = p_.const_cast();
        std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__::constructor_2(__return.clone(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*p_.upgrade().deref()) .copy_from()  }) ;
        return;
    }
    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_64_15__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >,
        r_: LvalueRef<CxxVector<i32>>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let p_ = p_.const_cast();
        std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_2(__return.clone(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*p_.upgrade().deref()) .copy_from()  }) ;
        return;
    }
}
libcc2rs::shared_static!(
    pub static filter_119: Value<std_ranges_views__Filter> =
        Rc::new(RefCell::new(<std_ranges_views__Filter>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: std___cpp2rust_tree_iterator_int__true_,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_false_ { _M_end : <std___cpp2rust_tree_iterator_int__true_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: std___cpp2rust_tree_iterator_int__true_,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Sentinel_true_ { _M_end : <std___cpp2rust_tree_iterator_int__true_ >::default() , } } } }
pub fn operator_eq_65(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        operator_eq_83(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
pub fn iter_move_120(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>,
) -> i32 {
    let i_ = i_.const_cast();
    {
        return ({
            std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : std___cpp2rust_tree_iterator_int__true_ , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ > , mut current_: std___cpp2rust_tree_iterator_int__true_ , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ >::default() ); field!(this, _M_current).write((current_ ).clone() ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return ( { __invoke_41 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ).const_cast() ) , ) } ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > { let this = this.as_pointer(); std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = this.as_pointer(); let mut tmp_ : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
return tmp_ ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { __base : <std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_false_ >::default() , _M_current : <std___cpp2rust_tree_iterator_int__true_ >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : std___cpp2rust_tree_iterator_int__true_ , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return ( { __invoke_56 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ).const_cast() ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_true_ { __base : <std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____iter_cat_true_ >::default() , _M_current : <std___cpp2rust_tree_iterator_int__true_ >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___> for std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ > ) -> Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ , fun_: FnPtr<fn(i32 ,) -> i32 > , ) { let fun_ : Value<FnPtr<fn(i32 ,) -> i32 > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_views_cpp_26_34__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_set_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
pub fn operator_eq_121(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_122(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        __normal_iterator_operator_Spaceship_123(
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_false_ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> f64 { let this = this.const_cast(); return ( { __invoke_46 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) } ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { let this = this.as_pointer(); let mut tmp_ : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
return tmp_ ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type DifferenceType = i64 ; type ValueType = f64 ; type Pointer = () ; type Reference = f64 ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_124(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        __normal_iterator_operator_Spaceship_123(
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30_____iter_cat_true_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__>::null() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> f64 { let this = this.const_cast(); return ( { __invoke_57 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_true_ { type DifferenceType = i64 ; type ValueType = f64 ; type Pointer = () ; type Reference = f64 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ > ) -> Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ > ) -> Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__>(offset_of_field!(std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__, __base))) } }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , fun_: FnPtr<fn(i32 ,) -> f64 > , ) { let fun_ : Value<FnPtr<fn(i32 ,) -> f64 > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_views_cpp_41_30__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_53: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_53, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_53.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_54: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_54, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_54.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_ { #[offset(0)] #[byte_size(16)] _M_end : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator , }
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_1(field_ptr!(this, _M_end)) ;
} }
pub fn operator_eq_125(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        operator_eq_115(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ , #[offset(0)] #[byte_size(16)] _M_current : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator , #[offset(16)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_> for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_> for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_>(offset_of_field!(std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_, __base))) } }
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { { return BidirectionalIteratorTag ;
} } panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator::constructor_1(field_ptr!(this, _M_current)) ;
field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > , mut current_: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); field!(this, _M_current).write((current_ ).clone() ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return ( { __invoke_54 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (( { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ).as_pointer() ) , ) } ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > { let this = this.as_pointer(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15____Iterator :: operator_inc_8 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ , #[offset(0)] #[byte_size(16)] pub _M_base : std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___> for std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > ) -> Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ > ) -> Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__>(offset_of_field!(std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__, __base))) } }
impl std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ { pub  fn constructor_2(this: Ptr<Self>, base_: ParameterObject<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >, fun_: FnPtr<fn(i32 ,) -> i32 > , ) { let base_ = base_.as_pointer(); let fun_ : Value<FnPtr<fn(i32 ,) -> i32 > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13___ >::default() ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind((base_ ).clone() )) ;
std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ( { std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ( { std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_fun).write({ (*_a0.upgrade().deref()) . _M_fun .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
pub fn operator_eq_126(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_127(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        __normal_iterator_operator_Spaceship_123(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
pub fn iter_move_128(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >>,
) -> i32 {
    let i_ = i_.const_cast();
    {
        return ({
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ > ) -> Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_>(offset_of_field!(std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_, __base))) } }
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_false_ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return ( { __invoke_54 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) } ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_index ( this: LvalueRef<Const<Self>> , mut n_ : i64 , ) -> i32 { let this = this.const_cast(); return ( { __invoke_54 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((( n_ as isize ) ))); Subscripting::subscripting((field_ptr!(this , _M_current) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_129(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        __normal_iterator_operator_Spaceship_130(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    });
}
pub fn iter_move_131(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >>,
) -> i32 {
    let i_ = i_.const_cast();
    {
        return ({
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , )
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > , }
impl Upcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ {  fn downcast(__p: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ > ) -> Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_>(offset_of_field!(std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_, __base))) } }
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13_____iter_cat_true_ >::default() ); Constructor::construct((field_ptr!(this, _M_current)), (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return ( { __invoke_55 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).const_cast() ) , ) } ) ;
} pub fn operator_index ( this: LvalueRef<Const<Self>> , mut n_ : i64 , ) -> i32 { let this = this.const_cast(); return ( { __invoke_55 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_fun) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((( n_ as isize ) ))); Subscripting::subscripting((field_ptr!(this , _M_current) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ , #[offset(0)] #[byte_size(24)] _M_base : std_ranges_owning_view_std_vector_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__ , }
impl Upcast<std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___> for std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ {  fn upcast(__p: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ > ) -> Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__> for std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ > ) -> Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__>(offset_of_field!(std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__, __base))) } }
impl std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ >::default() ); std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_1(field_ptr!(this, _M_base)) ;
std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__::constructor_1(field_ptr!(this, _M_fun)) ;
} pub  fn constructor_2(this: Ptr<Self>, base_: ParameterObject<std_ranges_owning_view_std_vector_int__std_allocator_int___ >, fun_: FnPtr<fn(i32 ,) -> i32 > , ) { let base_ = base_.as_pointer(); let fun_ : Value<FnPtr<fn(i32 ,) -> i32 > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ >::default() ); std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_3(field_ptr!(this, _M_base), RvalueRef::bind((base_ ).clone() )) ;
std_ranges___detail___box__lambda_at_ranges_views_cpp_65_13__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_55, std_ranges___access__Begin :: operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_55.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { let this = this.const_cast(); { temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_56, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_56.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_57, std_ranges___access__End :: operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_57.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_10 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ { let this = this.const_cast(); { temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_true_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_58, std_ranges___access__End :: operator_call_2_const_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_58.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn size_11 ( this: LvalueRef<Self> , ) -> usize { let this = this.as_pointer(); return ( { std_ranges___access__Size :: operator_call_2_class_std_ranges_owning_view_class_std_vector_int____ref ( LvalueRef::bind(size_16.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_3(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_fun).write({ (*_a0.upgrade().deref()) . _M_fun .clone() } ); } }
libcc2rs::shared_static!(
    pub static _S_arity_132: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_133: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn operator_call_1_class_std_set_int__ref_const_class__lambda_at_ranges_views_cpp_26_34__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<std_set_int__std_less_int___std_allocator_int__ >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> i32 > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cpp_41_30__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> f64 > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_64_15___const_class__lambda_at_ranges_views_cpp_65_13__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ >,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ >,
        f_: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        {
            temporary!(__tmp_59: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_59, std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15__::constructor_5(__tmp_59.as_pointer(), RvalueRef::bind((r_ ).clone() )) )) , { (*f_.upgrade().deref()) .copy_from()  })
        };
        return;
    }
    pub fn operator_call_1_class_std_vector_int__const_class__lambda_at_ranges_views_cpp_65_13__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ >,
        r_: RvalueRef<CxxVector<i32>>,
        f_: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        {
            temporary!(__tmp_60: Value<std_ranges_owning_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_60, std_ranges_owning_view_std_vector_int__std_allocator_int___::constructor_2(__tmp_60.as_pointer(), RvalueRef::bind((r_ ).clone() )) )) , { (*f_.upgrade().deref()) .copy_from()  })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static transform_134: Value<std_ranges_views__Transform> =
        Rc::new(RefCell::new(<std_ranges_views__Transform>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___,
    #[offset(0)]
    #[byte_size(8)]
    pub _M_base: std_ranges_ref_view_intarr3arr_,
    #[offset(8)]
    _M_count: isize,
}
impl Upcast<std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___>
    for std_ranges_take_view_std_ranges_ref_view_intarr3arr__
{
    fn upcast(
        __p: Ptr<std_ranges_take_view_std_ranges_ref_view_intarr3arr__>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_take_view_std_ranges_ref_view_intarr3arr__>
    for std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___>,
    ) -> Ptr<std_ranges_take_view_std_ranges_ref_view_intarr3arr__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_take_view_std_ranges_ref_view_intarr3arr__>(
                offset_of_field!(
                    std_ranges_take_view_std_ranges_ref_view_intarr3arr__,
                    __base
                ),
            )
        })
    }
}
impl std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_intarr3arr_,
        mut count_: isize,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_take_view_std_ranges_ref_view_intarr3arr___ >::default() );
        field!(this, _M_base).write((base_).clone());
        field!(this, _M_count).write(count_);
    }
    pub fn begin_6(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        {
            {
                return ({
                    std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn end_8(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        {
            {
                return ( { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) . offset ( ( ( { std_ranges_take_view_std_ranges_ref_view_intarr3arr__::size_10 ( LvalueRef::bind(this.clone()) , ) } ) ) as isize ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn size_10(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        let mut n_: usize = ({
            std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_intarr3arr__ref ( LvalueRef::bind(size_16.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
        });
        return libcc2rs::min(
            (n_ as u64),
            ((this.with(|__s| __s._M_count) as usize) as u64),
        );
    }
}
libcc2rs::shared_static!(
    pub static __is_empty_view_135: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_empty_view_136: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_basic_string_view_137: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_basic_string_view_138: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_iota_view_139: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_iota_view_140: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_repeat_view_141: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_repeat_view_142: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static _S_arity_143: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_144: Value<bool> = Rc::new(RefCell::new(true));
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
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>
    for std_ranges_views__Take
{
    fn upcast(
        __p: Ptr<std_ranges_views__Take>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Take>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>,
    ) -> Ptr<std_ranges_views__Take> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Take>(offset_of_field!(
                std_ranges_views__Take,
                __base
            ))
        })
    }
}
impl std_ranges_views__Take {
    pub fn operator_call_1_int__ref_arr3arr_long(
        this: LvalueRef<Const<Self>>,
        r_: Ptr<i32>,
        mut n_: i64,
    ) -> std_ranges_take_view_std_ranges_ref_view_intarr3arr__ {
        let this = this.const_cast();
        {
            {
                {
                    return {
                        let __v: Value<std_ranges_take_view_std_ranges_ref_view_intarr3arr__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_take_view_std_ranges_ref_view_intarr3arr__::constructor_2(
                            __v.as_pointer(),
                            {
                                let __v: Value<std_ranges_ref_view_intarr3arr_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_ranges_ref_view_intarr3arr_::constructor_1_1(
                                    __v.as_pointer(),
                                    (r_).clone(),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            (n_ as isize),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static take_145: Value<std_ranges_views__Take> =
        Rc::new(RefCell::new(<std_ranges_views__Take>::default()));
);
libcc2rs::shared_static!(
    static _S_needs_cached_begin_146: Value<bool> = Rc::new(RefCell::new(!((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_array_int__3__ , #[offset(8)] _M_count : isize , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3_____0_ , }
impl Upcast<std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____>
    for std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___
{
    fn upcast(
        __p: Ptr<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___>,
    ) -> Ptr<std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____>
    {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___>
    for std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____
{
    fn downcast(
        __p: Ptr<
            std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____,
        >,
    ) -> Ptr<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___>(
                offset_of_field!(
                    std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___,
                    __base
                ),
            )
        })
    }
}
impl std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base_: std_ranges_ref_view_std_array_int__3__,
        mut count_: isize,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_drop_view_std_ranges_ref_view_std_array_int__3____ >::default() );
        field!(this, _M_base).write((base_).clone());
        field!(this, _M_count).write(count_);
        field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3_____0_ >::default() );
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub fn begin_6(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_ranges___next_fn::operator_call_4_int_ptr_int_ptr(
                LvalueRef::bind(next_39.with(|v| v.as_pointer())),
                ({
                    std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }),
                this.with(|__s| __s._M_count),
                ({
                    std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }),
            )
        });
    }
    pub fn end_8(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_struct_std_array_int__3____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
        });
    }
}
libcc2rs::shared_static!(
    pub static _S_arity_147: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_148: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Drop {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_>
    for std_ranges_views__Drop
{
    fn upcast(
        __p: Ptr<std_ranges_views__Drop>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Drop>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_>,
    ) -> Ptr<std_ranges_views__Drop> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Drop>(offset_of_field!(
                std_ranges_views__Drop,
                __base
            ))
        })
    }
}
impl std_ranges_views__Drop {
    pub fn operator_call_1_struct_std_array_int__3__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Box<[i32]>>,
        mut n_: i64,
    ) -> std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                {
                    return {
                        let __v: Value<
                            std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___,
                        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___::constructor_2(
                            __v.as_pointer(),
                            {
                                let __v: Value<std_ranges_ref_view_std_array_int__3__> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_ranges_ref_view_std_array_int__3__::constructor_1_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind((r_).clone()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            (n_ as isize),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static drop_149: Value<std_ranges_views__Drop> =
        Rc::new(RefCell::new(<std_ranges_views__Drop>::default()));
);
libcc2rs::shared_static!(
    static _S_needs_cached_begin_150: Value<bool> =
        Rc::new(RefCell::new((!(true)) && (!((false) && (false)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_list_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int______0_ , }
impl Upcast<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____> for std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {  fn upcast(__p: Ptr< std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ > ) -> Ptr< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ > ) -> Ptr< std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____>(offset_of_field!(std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____, __base))) } }
impl std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut r_: std_ranges_ref_view_std_list_int__std_allocator_int___,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((r_).clone());
        field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_list_int__std_allocator_int______0_ >::default() );
    }
    pub fn begin_6(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = this.as_pointer();
        return ({
            make_reverse_iterator_4(
                ({
                    std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }),
            )
        });
    }
    pub fn end_8(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
        let this = this.as_pointer();
        return ({
            make_reverse_iterator_4(
                ({
                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_list_int____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }),
            )
        });
    }
}
libcc2rs::shared_static!(
    static _S_needs_cached_begin_151: Value<bool> =
        Rc::new(RefCell::new((!(true)) && (!((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char______0_ , }
impl Upcast<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, mut r_: std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() ); field!(this, _M_base).write((r_ ).clone() ); field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char______0_ >::default() ); } pub fn begin_6 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = this.as_pointer(); { temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return ( { temporary!(__tmp_61, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_15.with(|v| v.as_pointer()) ) , __tmp_61.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); make_reverse_iterator_5 ( ParameterObject::bind(__tmp_61.as_pointer()) , ) } ) } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { let this = this.as_pointer(); { temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return ( { temporary!(__tmp_62, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(begin_14.with(|v| v.as_pointer()) ) , __tmp_62.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); make_reverse_iterator_5 ( ParameterObject::bind(__tmp_62.as_pointer()) , ) } ) } ;
} }
libcc2rs::shared_static!(
    pub static __is_reversible_subrange_152: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reversible_subrange_153: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reverse_view_154: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_reverse_view_155: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_call_op_156: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Reverse {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_>
    for std_ranges_views__Reverse
{
    fn upcast(
        __p: Ptr<std_ranges_views__Reverse>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Reverse>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_>,
    ) -> Ptr<std_ranges_views__Reverse> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Reverse>(offset_of_field!(
                std_ranges_views__Reverse,
                __base
            ))
        })
    }
}
impl std_ranges_views__Reverse {
    pub fn operator_call_1_class_std_list_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_list_int__std_allocator_int__>,
    ) -> std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_list_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_list_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_1_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<Vec<i8> >, ) -> std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static reverse_157: Value<std_ranges_views__Reverse> =
        Rc::new(RefCell::new(<std_ranges_views__Reverse>::default()));
);
libcc2rs::shared_static!(
    pub static elements_158: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
libcc2rs::shared_static!(
    pub static elements_159: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_> for std_set_int__std_less_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_set_int__std_less_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_set_int__std_less_int___std_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > ) -> Ptr< std_set_int__std_less_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_set_int__std_less_int___std_allocator_int__>(offset_of_field!(std_set_int__std_less_int___std_allocator_int__, __base))) } }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<i32>>) {
        let __a0 = __a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
    }
}
pub fn test_b_1_160() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 1, 4, 2,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(s, (std_set_int__std_less_int___std_allocator_int__), |s| {
        temporary!(__tmp_64: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_63: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_set_int__std_less_int___std_allocator_int__::constructor_11(
            s.clone(),
            ParameterObject::bind(temporary!(
                __tmp_63 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_64 = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,]))))
                        .decay()),
                    3
                )))
            )),
        )
    });
    {
        temporary!(__tmp_65: Value<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__ > = { temporary!(__tmp_68: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_67: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_26_34__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_66: Value<std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_70: Value<FnPtr<fn(i32 ,) -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_69: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_27_31__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_65, ( { temporary!(__tmp_66 = Rc::new(RefCell::new(( { temporary!(__tmp_67 = Rc::new(RefCell::new(( { temporary!(__tmp_68 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,) -> i32 >::new ( | mut x : i32 , | -> i32 { { return ( x * x ) ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_26_34_ ( LvalueRef::bind(field_ptr!(transform_134.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_68.as_pointer() ) , ) } ) ))); operator_bitor_100 ( LvalueRef ::bind ( s .as_pointer() ) , RvalueRef ::bind ( __tmp_67.as_pointer() ) , ) } ) ))); temporary!(__tmp_69 = Rc::new(RefCell::new(( { temporary!(__tmp_70 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { { return ( x > 1 ) ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_views_cpp_27_31_ ( LvalueRef::bind(field_ptr!(filter_119.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_70.as_pointer() ) , ) } ) ))); operator_bitor_101 ( __tmp_65.as_pointer() , RvalueRef ::bind ( __tmp_66.as_pointer() ) , RvalueRef ::bind ( __tmp_69.as_pointer() ) , ) } ) ) } ;
        let __begin1 : Value<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > = Rc::new(RefCell::new(( { std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__::begin ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        let __end1 : Value<std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator > = Rc::new(RefCell::new(( { std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31__::end ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        'loop_: while !({
            operator_eq_112(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = ({
                    std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                });
                printf!(b"%d ", x);
            }
            std_ranges_filter_view_std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34_____lambda_at_ranges_views_cpp_27_31____Iterator :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    object!(l, (std_list_int__std_allocator_int__), |l| {
        temporary!(__tmp_72: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_71: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_int__std_allocator_int__::constructor_6(
            l.clone(),
            ParameterObject::bind(temporary!(
                __tmp_71 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_72 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                        .decay()),
                    3
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_73 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        temporary!(__tmp_74: Value<std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____,
        > = temporary!(
            __tmp_74 = Rc::new(RefCell::new(
                ({
                    operator_bitor_102(
                        LvalueRef::bind(l.as_pointer()),
                        LvalueRef::bind(reverse_157.with(|v| v.as_pointer())),
                    )
                })
            ))
        );
        let __begin1: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> =
            Rc::new(RefCell::new(
                ({
                    std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____::begin_6 ( LvalueRef::bind((__range1 ).clone()) , )
                }),
            ));
        let __end1: Value<std_reverse_iterator_std___cpp2rust_list_iterator_int__false__> = Rc::new(
            RefCell::new(
                ({
                    std_ranges_reverse_view_std_ranges_ref_view_std_list_int__std_allocator_int____::end_8 ( LvalueRef::bind((__range1 ).clone()) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_1(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer()
                .read());
                printf!(b"%d ", x);
            }
            std_reverse_iterator_std___cpp2rust_list_iterator_int__false__::operator_inc_8(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(([7, 8, 9]))));
    {
        temporary!(__tmp_75: Value<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___> = {
            temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_76: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Drop__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(
                __tmp_75 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_76 = Rc::new(RefCell::new(
                                ({
                                    temporary!(__tmp_77 = Rc::new(RefCell::new(1)));
                                    std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Drop_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(drop_149.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_77.as_pointer() ) , )
                                })
                            ))
                        );
                        operator_bitor_103(
                            LvalueRef::bind(a.as_pointer()),
                            RvalueRef::bind(__tmp_76.as_pointer()),
                        )
                    })
                ))
            )
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___::begin_6(
                    LvalueRef::bind((__range1).clone()),
                )
            }),
        ));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_ranges_drop_view_std_ranges_ref_view_std_array_int__3___::end_8(
                    LvalueRef::bind((__range1).clone()),
                )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = ((*__begin1.borrow()).read());
            printf!(b"%d ", x);
        }
    }
    let c: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    {
        temporary!(__tmp_78: Value<std_ranges_take_view_std_ranges_ref_view_intarr3arr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_ranges_take_view_std_ranges_ref_view_intarr3arr__> = {
            temporary!(__tmp_80: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_79: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(
                __tmp_78 = Rc::new(RefCell::new(
                    ({
                        temporary!(
                            __tmp_79 = Rc::new(RefCell::new(
                                ({
                                    temporary!(__tmp_80 = Rc::new(RefCell::new(2)));
                                    std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(take_145.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_80.as_pointer() ) , )
                                })
                            ))
                        );
                        operator_bitor_104(c.decay(), RvalueRef::bind(__tmp_79.as_pointer()))
                    })
                ))
            )
        };
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_ranges_take_view_std_ranges_ref_view_intarr3arr__::begin_6(LvalueRef::bind(
                    (__range1).clone(),
                ))
            }),
        ));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_ranges_take_view_std_ranges_ref_view_intarr3arr__::end_8(LvalueRef::bind(
                    (__range1).clone(),
                ))
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = ((*__begin1.borrow()).read());
            printf!(b"%d ", x);
        }
    }
    let t: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_t = DestroyGuard::new(&t);
    {
        temporary!(__tmp_81: Value<std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > = temporary!(__tmp_81 = Rc::new(RefCell::new(( { operator_bitor_105 ( LvalueRef ::bind ( t .as_pointer() ) , LvalueRef ::bind ( reverse_157.with(|v| v.as_pointer()) ) , ) } ) ))) ;
        let __begin1 : Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(( { std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_6 ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        let __end1 : Value<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(( { std_ranges_reverse_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        'loop_: while !({
            operator_eq_3(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut ch : i8 = ((( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer().read()) ;
                {
                    let mut __tmp_82 = { (ch as i32) };
                    match libcc2rs::c_stdout().write_stream(&[(__tmp_82) as u8]) {
                        1 => (__tmp_82) as u8 as i32,
                        _ => -1,
                    }
                };
            }
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    let e : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__ > = Rc::new(RefCell::new({ temporary!(__tmp_84: Value<FnPtr<fn(i32 ,) -> f64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_83: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_41_30__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_83 = Rc::new(RefCell::new(( { temporary!(__tmp_84 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,) -> f64 >::new ( | mut x : i32 , | -> f64 { { return ( ( x as f64 ) + 0.5_f64 ) ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_41_30_ ( LvalueRef::bind(field_ptr!(transform_134.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_84.as_pointer() ) , ) } ) ))); operator_bitor_106 ( LvalueRef ::bind ( v .as_pointer() ) , RvalueRef ::bind ( __tmp_83.as_pointer() ) , ) } ) } )) ;
    object!(d, (CxxVector<f64>), |d| {
        temporary!(__tmp_85: Value<CxxAllocator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_85 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_161(
                d.clone(),
                ({
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__::begin_5 ( LvalueRef::bind(e .as_pointer() ) , )
                }),
                ({
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_41_30__::end_8 ( LvalueRef::bind(e .as_pointer() ) , )
                }),
                LvalueRef::bind(__tmp_85.as_pointer()),
            )
        })
    });
    printf!(
        b"%.1f %zu\n",
        (({ (*d.borrow()).element((0_usize)) }).read()),
        (*d.borrow()).size()
    );
}
pub fn test_b_2_162() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 1, 4, 2,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_86: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_86 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"1 2 3 x")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    {
        temporary!(__tmp_87: Value<std_ranges_basic_istream_view_int__char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_ranges_basic_istream_view_int__char__std_char_traits_char__> = temporary!(
            __tmp_87,
            std_ranges_basic_istream_view_int__char__std_char_traits_char__::constructor_1(
                __tmp_87.as_pointer(),
                LvalueRef::bind(in_.as_pointer())
            )
        );
        let __begin1: Value<std_ranges_basic_istream_view_int__char___Iterator> =
            Rc::new(RefCell::new(
                ({
                    std_ranges_basic_istream_view_int__char__std_char_traits_char__::begin(
                        LvalueRef::bind((__range1).clone()),
                    )
                }),
            ));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({
                std_ranges_basic_istream_view_int__char__std_char_traits_char__::end(
                    LvalueRef::bind((__range1).clone()),
                )
            }),
        ));
        'loop_: while !({
            operator_eq_88(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std_ranges_basic_istream_view_int__char___Iterator::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer()
                .read());
                printf!(b"%d ", x);
            }
            std_ranges_basic_istream_view_int__char___Iterator::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    let in2: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_88: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_88 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"a bb")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_in2 = DestroyGuard::new(&in2);
    {
        temporary!(__tmp_89: Value<std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__ > = temporary!(__tmp_89, std_ranges_views__Istream_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call_1_char_struct_std_char_traits_char_ ( LvalueRef::bind(istream_90.with(|v| v.as_pointer()) ) , __tmp_89.as_pointer() , LvalueRef ::bind ( in2 .as_pointer() ) , ) ) ;
        let __begin1: Value<std_ranges_basic_istream_view_std_basic_string_char___char___Iterator> =
            Rc::new(RefCell::new(
                ({
                    std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::begin ( LvalueRef::bind((__range1 ).clone()) , )
                }),
            ));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({
                std_ranges_basic_istream_view_std_basic_string_char__std_char_traits_char___std_allocator_char____char__std_char_traits_char__::end ( LvalueRef::bind((__range1 ).clone()) , )
            }),
        ));
        'loop_: while !({
            operator_eq_89(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let w : Ptr< Vec<i8> > = (( { std_ranges_basic_istream_view_std_basic_string_char___char___Iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(b"%s ", (w.decay()));
            }
            std_ranges_basic_istream_view_std_basic_string_char___char___Iterator::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    std_ranges___copy_fn::operator_call_2_class_std_vector_int__ref_class_std_ostream_iterator_int_(
        LvalueRef::bind(copy_64.with(|v| v.as_pointer())),
        LvalueRef::bind(v.as_pointer()),
        {
            let __v: Value<std_ostream_iterator_int__char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(libcc2rs::cout()),
                Ptr::<i8>::from_string_literal(b","),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        },
    );
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
    };
}
pub fn test_b_3_163() {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 1, 4, 2,])))).decay()),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let cap: Value<i32> = Rc::new(RefCell::new(3));
    object!(big, (std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29__ ), |big| { temporary!(__tmp_91: Value<FnPtr<fn(i32 ,) -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_90: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_61_29__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_90 = Rc::new(RefCell::new(( { temporary!(__tmp_91 = Rc::new(RefCell::new(lambda! ( { let cap : Value<i32 > = Rc::new(RefCell::new((*cap.borrow()) )) ;
} , | mut x : i32 , | -> bool { return ( x > (*cap.borrow()) ) ;
} ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_views_cpp_61_29_ ( LvalueRef::bind(field_ptr!(filter_119.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_91.as_pointer() ) , ) } ) ))); operator_bitor_107 ( big.clone() , LvalueRef ::bind ( v .as_pointer() ) , RvalueRef ::bind ( __tmp_90.as_pointer() ) , ) } )  });
    printf!( b"%d %d " , ( ( { std_ranges___distance_fn :: operator_call_3_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_61_29___ref ( LvalueRef::bind(distance_38.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( big .as_pointer() ) , ) } ) as i32 ) , ((( { std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::front_16 ( LvalueRef::bind(field_ptr!(big .as_pointer() , __base) ) , ) } ) ).as_pointer().read()) );
    printf!(
        b"%d ",
        (({
            std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_61_29___::empty_6 ( LvalueRef::bind(field_ptr!(big .as_pointer() , __base) ) , )
        }) as i32)
    );
    let even: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> bool>::new(
        |mut x: i32| -> bool {
            {
                return ((x % 2) == 0);
            }
        },
    )));
    let sq: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return (x * x);
            }
        },
    )));
    let pipe : Value<std_ranges_views___adaptor__Pipe_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15____std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13___ > = Rc::new(RefCell::new({ temporary!(__tmp_92: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_views_cpp_64_15__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_93: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_92 = Rc::new(RefCell::new(( { std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_views_cpp_64_15__ref ( LvalueRef::bind(field_ptr!(filter_119.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( even .as_pointer() ) , ) } ) ))); temporary!(__tmp_93 = Rc::new(RefCell::new(( { std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(field_ptr!(transform_134.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( sq .as_pointer() ) , ) } ) ))); operator_bitor_110 ( RvalueRef ::bind ( __tmp_92.as_pointer() ) , RvalueRef ::bind ( __tmp_93.as_pointer() ) , ) } ) } )) ;
    {
        temporary!(__tmp_94: Value<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__ > = temporary!(__tmp_94, operator_bitor_108 ( __tmp_94.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , LvalueRef ::bind ( pipe .as_pointer() ) , ) ) ;
        let __begin1 : Value<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(( { std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__::begin_5 ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        let __end1 : Value<std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(( { std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13__::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        'loop_: while !({
            operator_eq_125(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = ({
                    std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                });
                printf!(b"%d ", x);
            }
            std_ranges_transform_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_64_15_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    object!(own, (std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__ ), |own| { temporary!(__tmp_95: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_96: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_views_cpp_65_13__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_95, CxxVector::construct((__tmp_95.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new(((Rc::new(RefCell::new(Box::<[_]>::from( [ 1 , 2 , 3 , ] ) ))).decay() ), 3) ))).as_pointer()).bind_parameter_object(),)) ); temporary!(__tmp_96 = Rc::new(RefCell::new(( { std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_views_cpp_65_13__ref ( LvalueRef::bind(field_ptr!(transform_134.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( sq .as_pointer() ) , ) } ) ))); operator_bitor_109 ( own.clone() , RvalueRef ::bind ( __tmp_95.as_pointer() ) , RvalueRef ::bind ( __tmp_96.as_pointer() ) , ) } )  });
    {
        let __begin1 : Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(( { std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::begin_5 ( LvalueRef::bind(own .as_pointer() ) , ) } ) )) ;
        let __end1 : Value<std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ > = Rc::new(RefCell::new(( { std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::end_8 ( LvalueRef::bind(own .as_pointer() ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_126(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = ({
                    std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                });
                printf!(b"%d ", x);
            }
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int_____lambda_at_ranges_views_cpp_65_13____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(
        b"%d %d\n",
        ({
            std_ranges_view_interface_std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13___ :: operator_index_20_class_std_ranges_transform_view_class_std_ranges_owning_view_class_std_vector_int_____class__lambda_at_ranges_views_cpp_65_13__ ( LvalueRef::bind(field_ptr!(own .as_pointer() , __base) ) , 1_i64 , )
        }),
        (({
            std_ranges_transform_view_std_ranges_owning_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cpp_65_13__::size_11 ( LvalueRef::bind(own .as_pointer() ) , )
        }) as i32)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_b_1_160() });
    ({ test_b_2_162() });
    ({ test_b_3_163() });
    return 0;
}
pub fn ref_113(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> Ptr<FnPtr<fn(i32) -> bool>> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn ref_114(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> Ptr<FnPtr<fn(i32) -> bool>> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn ref_116(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> Ptr<FnPtr<fn(i32) -> bool>> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn reference_wrapper_operator_Call_44(
    wrapper: LvalueRef<Const<Ptr<FnPtr<fn(i32) -> bool>>>>,
    args: RvalueRef<i32>,
) -> bool {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_45(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn reference_wrapper_operator_Call_49(
    wrapper: LvalueRef<Const<Ptr<FnPtr<fn(i32) -> bool>>>>,
    args: LvalueRef<i32>,
) -> bool {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_50(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn reference_wrapper_operator_Call_52(
    wrapper: LvalueRef<Const<Ptr<FnPtr<fn(i32) -> bool>>>>,
    args: LvalueRef<i32>,
) -> bool {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_53(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn raw_address_164(
    object: LvalueRef<std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_165(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}pub fn construct_at_111 ( mut location : Ptr< std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ > , args_1: LvalueRef<Const<Tag<()> >>, args_2: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ >>, ) -> Ptr< std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >{
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = (( { raw_address_164 ( LvalueRef ::bind ( (location ).clone() ) , ) } ) ).reinterpret_cast::<std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__ >();
            std___cpp2rust_optional_storage_std_ranges_transform_view_std_ranges_ref_view_std_set_int__std_less_int___std_allocator_int______lambda_at_ranges_views_cpp_26_34____Iterator_false__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, LvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_86(
    mut location: Ptr<FnPtr<fn(i32) -> bool>>,
    args: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
) -> Ptr<FnPtr<fn(i32) -> bool>> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_165(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(i32) -> bool>>();
            (__p.clone()).write((*args.upgrade().deref()).copy_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_87(
    mut location: Ptr<FnPtr<fn(i32) -> bool>>,
    args: RvalueRef<FnPtr<fn(i32) -> bool>>,
) -> Ptr<FnPtr<fn(i32) -> bool>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_165(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<FnPtr<fn(i32) -> bool>>();
            (__p.clone()).write((*args.upgrade().deref()).move_from());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn array_begin_12(self_: LvalueRef<Box<[i32]>>) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return (self_.decay());
}
pub fn array_end_13(self_: LvalueRef<Box<[i32]>>) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return (self_.decay()).offset((3_u64) as isize);
}
pub fn __normal_iterator_operator_Spaceship_123(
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
pub fn __normal_iterator_operator_Spaceship_130(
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
pub fn vector_construct_values_161(
    __return: Ptr<CxxVector<f64>>,
    first : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_,
    last : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_,
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
) {
    let allocator = allocator.const_cast();
    let first : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ >  = Rc::new(RefCell::new(last)) ;
    object!(result, (CxxVector<f64>), |result| CxxVector::construct(
        (result.clone()),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    'loop_: while !({
        operator_eq_121(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            CxxVector::emplace_back(
                (result.as_pointer()).bind_lvalue(),
                ({
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , )
                }),
            );
        }
        std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    CxxVector::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type IndirectionResult = i32 ; fn indirection ( a: LvalueRef<Const<Self >>, ) -> i32 { let a = a.const_cast(); ( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Swappable for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type IndirectionResult = f64 ; fn indirection ( a: LvalueRef<Const<Self >>, ) -> f64 { let a = a.const_cast(); ( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_ref_view_std_set_int_____lambda_at_ranges_views_cpp_26_34____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_121 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! ( ( { operator_eq_121 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cpp_41_30____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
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
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_ranges___detail__CachedPosition_std_ranges_ref_view_std_array_int__3___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail__CachedPosition_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = default_sentinel_0.with(|_| ());
    let _ = disable_sized_range_6.with(|_| ());
    let _ = disable_sized_range_7.with(|_| ());
    let _ = disable_sized_range_8.with(|_| ());
    let _ = disable_sized_range_9.with(|_| ());
    let _ = disable_sized_range_10.with(|_| ());
    let _ = disable_sized_range_11.with(|_| ());
    let _ = begin_14.with(|_| ());
    let _ = end_15.with(|_| ());
    let _ = size_16.with(|_| ());
    let _ = empty_17.with(|_| ());
    let _ = data_18.with(|_| ());
    let _ = enable_view_20.with(|_| ());
    let _ = enable_view_21.with(|_| ());
    let _ = enable_view_22.with(|_| ());
    let _ = enable_view_23.with(|_| ());
    let _ = enable_view_24.with(|_| ());
    let _ = enable_view_25.with(|_| ());
    let _ = enable_view_26.with(|_| ());
    let _ = enable_view_27.with(|_| ());
    let _ = enable_view_28.with(|_| ());
    let _ = enable_view_29.with(|_| ());
    let _ = enable_view_30.with(|_| ());
    let _ = enable_view_31.with(|_| ());
    let _ = enable_view_32.with(|_| ());
    let _ = enable_view_33.with(|_| ());
    let _ = enable_view_34.with(|_| ());
    let _ = enable_view_35.with(|_| ());
    let _ = __is_initializer_list_36.with(|_| ());
    let _ = advance_37.with(|_| ());
    let _ = distance_38.with(|_| ());
    let _ = next_39.with(|_| ());
    let _ = prev_40.with(|_| ());
    let _ = __is_normal_iterator_58.with(|_| ());
    let _ = __is_normal_iterator_59.with(|_| ());
    let _ = __is_reverse_iterator_60.with(|_| ());
    let _ = __is_reverse_iterator_61.with(|_| ());
    let _ = __is_move_iterator_62.with(|_| ());
    let _ = copy_64.with(|_| ());
    let _ = find_if_66.with(|_| ());
    let _ = __is_span_84.with(|_| ());
    let _ = __is_span_85.with(|_| ());
    let _ = istream_90.with(|_| ());
    let _ = _S_has_simple_call_op_97.with(|_| ());
    let _ = _S_has_simple_call_op_98.with(|_| ());
    let _ = _S_arity_117.with(|_| ());
    let _ = _S_has_simple_extra_args_118.with(|_| ());
    let _ = filter_119.with(|_| ());
    let _ = _S_arity_132.with(|_| ());
    let _ = _S_has_simple_extra_args_133.with(|_| ());
    let _ = transform_134.with(|_| ());
    let _ = __is_empty_view_135.with(|_| ());
    let _ = __is_empty_view_136.with(|_| ());
    let _ = __is_basic_string_view_137.with(|_| ());
    let _ = __is_basic_string_view_138.with(|_| ());
    let _ = __is_iota_view_139.with(|_| ());
    let _ = __is_iota_view_140.with(|_| ());
    let _ = __is_repeat_view_141.with(|_| ());
    let _ = __is_repeat_view_142.with(|_| ());
    let _ = _S_arity_143.with(|_| ());
    let _ = _S_has_simple_extra_args_144.with(|_| ());
    let _ = take_145.with(|_| ());
    let _ = _S_needs_cached_begin_146.with(|_| ());
    let _ = _S_arity_147.with(|_| ());
    let _ = _S_has_simple_extra_args_148.with(|_| ());
    let _ = drop_149.with(|_| ());
    let _ = _S_needs_cached_begin_150.with(|_| ());
    let _ = _S_needs_cached_begin_151.with(|_| ());
    let _ = __is_reversible_subrange_152.with(|_| ());
    let _ = __is_reversible_subrange_153.with(|_| ());
    let _ = __is_reverse_view_154.with(|_| ());
    let _ = __is_reverse_view_155.with(|_| ());
    let _ = _S_has_simple_call_op_156.with(|_| ());
    let _ = reverse_157.with(|_| ());
    let _ = elements_158.with(|_| ());
    let _ = elements_159.with(|_| ());
}
