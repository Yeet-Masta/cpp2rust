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
pub struct std_ranges_equal_to {}
impl std_ranges_equal_to {
    pub fn operator_call_1_int_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        return { t_.read() } == { u_.read() };
    }
}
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
pub struct std_ranges___imove__IterMove___result_std_ranges_iota_view_int__int___Iterator_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_iota_view_int__int___Iterator_ref_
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
pub struct std_ranges___imove__IterMove___result_std___detail___projected_std_ranges_iota_view_int__int___Iterator__std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected_std_ranges_iota_view_int__int___Iterator__std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected_int_ptr__std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected_int_ptr__std_identity____type_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrconst_ref_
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
pub struct std_ranges___imove__IterMove___result_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptrconst_ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false__ref_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false__ref_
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
pub struct std_ranges___imove__IterMove {}
impl std_ranges___imove__IterMove {
    fn _S_noexcept_1_const_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_ref()
    -> bool {
        {
            return false;
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_const_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_ref ( this: LvalueRef<Const<Self>> , e_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let e_ = e_.const_cast();
        {
            {
                return {
                    std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_deref ( LvalueRef::bind((e_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static iter_move_0: Value<std_ranges___imove__IterMove> =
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
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn __invoke_2(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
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
pub fn __invoke_3(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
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
pub fn __invoke_4(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: RvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_equal_to::operator_call_1_int_int_ref(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static disable_sized_range_5: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_6: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_7: Value<bool> = Rc::new(RefCell::new(true));
);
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
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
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
    fn _S_noexcept_1_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref()
    -> bool {
        {
            {
                return false;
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
    pub fn operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) -> Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__>
    {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::begin ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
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
    pub fn operator_call_2_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>,
    ) -> Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__>
    {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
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
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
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
    fn _S_noexcept_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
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
    fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref()
    -> bool {
        {
            {
                return false;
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
    pub fn operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) -> Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__>
    {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::end_7 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , )
                };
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
    pub fn operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>,
    ) -> Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__>
    {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____::end_7 ( LvalueRef::bind((t_ ).clone()) , )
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
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            {
                return true;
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
    pub fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_int_::size() };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_int_>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_int_::size() };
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
    fn _S_noexcept_1_class_std_ranges_single_view_int__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_int_>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return {
                std_ranges_view_interface_std_ranges_single_view_int__::empty_7(LvalueRef::bind(
                    field_ptr!(t_, __base),
                ))
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_8: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_9: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_10: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_11: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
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
pub struct std_ranges_view_interface_std_ranges_single_view_int__ {}
impl std_ranges_view_interface_std_ranges_single_view_int__ {
    fn _M_derived_1(this: LvalueRef<Self>) -> LvalueRef<std_ranges_single_view_int_> {
        let this = this.as_pointer();
        const _: () = assert!(true, "derived_from<_Derived, view_interface<_Derived>>");;
        const _: () = assert!(true, "view<_Derived>");;
        return LvalueRef::bind(((this).clone()).derived_ptr::<std_ranges_single_view_int_>(
            offset_of_field!(std_ranges_single_view_int_, __base),
        ));
    }
    pub fn empty_7(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return ({
            std_ranges___access__Size::operator_call_2_class_std_ranges_single_view_int__ref(
                LvalueRef::bind(size_10.with(|v| v.as_pointer())),
                LvalueRef::bind(
                    ({
                        std_ranges_view_interface_std_ranges_single_view_int__::_M_derived_1(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        }) == 0_usize;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____
{}
impl std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ { fn _M_derived_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ > { let this = this.as_pointer(); const _: () = assert!(true , "derived_from<_Derived, view_interface<_Derived>>"); ;
;
const _: () = assert!(true , "view<_Derived>"); ;
;
return LvalueRef ::bind ( ((this ).clone()).derived_ptr::<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____>(offset_of_field!(std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____, __base)) ) ;
} pub fn empty_6 ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); return   { std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::_S_empty_4_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_______ ( LvalueRef ::bind ( (  { std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::_M_derived_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , ) }   ;
} pub fn front_16 ( this: LvalueRef<Self> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return { temporary!(__tmp_0: Value<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (  { std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::_M_derived_1 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , ) }   )))) , ) }   } ;
} fn _S_empty_4_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_______ ( t_: LvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) -> bool { let t_ = t_.as_pointer(); return { temporary!(__tmp_1: Value<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_1 = Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (t_ ).clone() ) , ) }   ))); temporary!(__tmp_2 = Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_join_view_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int________ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (t_ ).clone() ) , ) }   ))); operator_eq_12 ( LvalueRef ::bind ( __tmp_1.as_pointer() ) , LvalueRef ::bind ( __tmp_2.as_pointer() ) , ) }   } ;
} }
thread_local!(
    pub static enable_view_13: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
thread_local!(
    pub static enable_view_14: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
thread_local!(
    pub static enable_view_15: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
thread_local!(
    pub static enable_view_16: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_17: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_18: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __cpp2rust_construct_19(
    object: LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
    args: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_20((object).clone(), RvalueRef::bind((args).clone()))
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
thread_local!(
    static trivial__22: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ { #[offset(0)] #[byte_size(32)] pub __base : std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_ , }
impl std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if field!(field!(this , __base), has_value_).read() { field!(field!(this , __base), has_value_) .write( false ) ;
;
} } pub fn operator_deref_24 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >> { let this = this.const_cast(); return LvalueRef ::bind ( (anon_21::value_(field_ptr!(field_ptr!(this , __base) , anon_21) ) ).clone() ) ;
} pub fn has_value ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return field!(field!(this , __base), has_value_).read() ;
} pub fn operator_assign_15_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_0 ( this: LvalueRef<Self> , value: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >, ) -> LvalueRef<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ > { let this = this.as_pointer(); let value = value.as_pointer(); if field!(field!(this , __base), has_value_).read() { MoveAssignable::move_assign(((anon_21::value_(field_ptr!(field_ptr!(this , __base) , anon_21) ) ).clone()).bind_lvalue(), ((value ).clone()).bind_rvalue()).as_pointer() ;
} else {   { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::construct_36_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} fn construct_36_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >, ) { let this = this.as_pointer(); let args = args.as_pointer();   { __cpp2rust_construct_19 ( LvalueRef ::bind ( (anon_21::value_(field_ptr!(field_ptr!(this , __base) , anon_21) ) ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
field!(field!(this , __base), has_value_) .write( true ) ;
} }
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
    pub static cpp2rust_is_trivial_optional_23: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(24)]
pub struct anon_21 {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
}
impl anon_21 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }    pub fn value_(this: Ptr<Self>) -> Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >{
        this.reinterpret_cast()
    }
}
impl Default for anon_21 {
    fn default() -> Self {
        <anon_21 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_
{
    #[offset(0)]
    #[byte_size(24)]
    pub anon_21: anon_21,
    #[offset(24)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator__true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, anon_21).write({ let __u: Value<anon_21> = Rc::new(RefCell::new(<anon_21 as ZeroInitialization>::zero_init())); anon_21::none_(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, has_value_).write(false ); } }
pub fn operator_eq_29(
    a: LvalueRef<Const<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ >>,
    b: LvalueRef<Const<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({
            std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind((a ).clone()) , )
        }) as i32
    } == {
        ({
            std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind((b ).clone()) , )
        }) as i32
    }) && ((!({
        std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind((a ).clone()) , )
    })) || ({
        operator_eq_30 ( LvalueRef ::bind ( (  { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast() ) , )
    }));
}
pub fn operator_ne_31(
    a: LvalueRef<Const<std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ >>,
    b: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (!({
        std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::has_value ( LvalueRef::bind((a ).clone()) , )
    })) || (!({
        operator_eq_30 ( LvalueRef ::bind ( (  { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) , LvalueRef ::bind ( (b ).clone() ) , )
    }));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(8)] pub value : Ptr< std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > , }
impl std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { value : Ptr::<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_
{
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<
        Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__>,
    >,
}
impl std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { value : Ptr::<Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_construct_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_ ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); field!(field!(this , _M_payload), value) .write( { Ptr::alloc(  *args.upgrade().deref()  )  } ) ;
field!(this , _M_engaged) .write( true ) ;
} }
impl Default for std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , }
impl std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return field!(field!(this , _M_payload), _M_engaged).read() ;
} pub fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > { let this = this.const_cast(); return LvalueRef ::bind ( field!(field!(field!(this , _M_payload), _M_payload), value).cloned() ) ;
} pub fn _M_reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
field!(field!(field!(this , _M_payload), _M_payload), value) .write( Ptr::<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_>::null() ) ;
field!(field!(this , _M_payload), _M_engaged) .write( false ) ;
} }
impl Destructible for std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ , }
impl std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Destructible for std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { { std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ >::default() , } } } }
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, mut i_: std_ranges_iota_view_int__int___Iterator , mut s_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(i_ ); field!(this, _M_end).write(s_ ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
thread_local!(
    static _S_store_size_32: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_
{}
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: u64) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(4)] _M_begin : std_ranges_iota_view_int__int___Iterator , #[offset(4)] #[byte_size(4)] _M_end : std_ranges_iota_view_int__int___Iterator , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ , }
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(<std_ranges_iota_view_int__int___Iterator >::default() ); field!(this, _M_end).write(<std_ranges_iota_view_int__int___Iterator >::default() ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this = this.const_cast(); return field!(this , _M_begin).read() ;
} pub fn end ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this = this.const_cast(); return field!(this , _M_end).read() ;
} }
pub fn get_33(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ = r_.as_pointer();
    {
        return {
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((r_ ).clone()) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn get_34(
    r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> std_ranges_iota_view_int__int___Iterator {
    let r_ = r_.as_pointer();
    {
        return {
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((r_ ).clone()) , )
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
    pub fn operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : std_ranges_iota_view_int__int___Iterator , last1_ : std_ranges_iota_view_int__int___Iterator , mut first2_ : Ptr< i32 > , mut last2_ : Ptr< i32 > , pred_ : std_ranges_equal_to , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let first1_: Value<std_ranges_iota_view_int__int___Iterator> =
            Rc::new(RefCell::new(first1_));
        let last1_: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(last1_));
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        if ({
            operator_eq_35(
                LvalueRef::bind(first1_.as_pointer()),
                LvalueRef::bind(last1_.as_pointer()),
            )
        }) || ({ (first2_).clone() } == { (last2_).clone() })
        {
            return {
                let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *first1_.borrow()   }, {  *first1_.borrow()   }) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        'loop_: while true {
            'loop_: while true {
                if {
                    operator_eq_35(
                        LvalueRef::bind(first1_.as_pointer()),
                        LvalueRef::bind(last1_.as_pointer()),
                    )
                } {
                    return {
                        let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *first1_.borrow()   }, {  *first1_.borrow()   }) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        __invoke_4 ( LvalueRef ::bind ( pred_ .as_pointer() ) , RvalueRef ::bind ( (  { temporary!(__tmp_3 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(first1_ .as_pointer() ) , ) }   ))); __invoke_2 ( LvalueRef ::bind ( proj1_ .as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { __invoke_3 ( LvalueRef ::bind ( proj2_ .as_pointer() ) , LvalueRef ::bind ( (first2_ ).clone() ) , ) }   ).as_pointer() ) , )
                    }
                } {
                    break;
                }
                std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                    first1_.as_pointer(),
                ));
            }
            let cur1_: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(*first1_.borrow()));
            let mut cur2_: Ptr<i32> = (first2_).clone();
            'loop_: while true {
                if { (*cur2_.prefix_inc()).clone() } == { (last2_).clone() } {
                    return {
                        let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *first1_.borrow()   }, {  *(  { std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(cur1_ .as_pointer() ) , ) }   ).as_pointer().upgrade().deref()   }) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    operator_eq_35(
                        LvalueRef::bind(
                            ({
                                std_ranges_iota_view_int__int___Iterator::operator_inc_5(
                                    LvalueRef::bind(cur1_.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(last1_.as_pointer()),
                    )
                } {
                    return {
                        let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *cur1_.borrow()   }, {  *cur1_.borrow()   }) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
                if {
                    temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !(({
                        __invoke_4 ( LvalueRef ::bind ( pred_ .as_pointer() ) , RvalueRef ::bind ( (  { temporary!(__tmp_4 = Rc::new(RefCell::new(  { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(cur1_ .as_pointer() ) , ) }   ))); __invoke_2 ( LvalueRef ::bind ( proj1_ .as_pointer() ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { __invoke_3 ( LvalueRef ::bind ( proj2_ .as_pointer() ) , LvalueRef ::bind ( (cur2_ ).clone() ) , ) }   ).as_pointer() ) , )
                    }) as bool)
                } {
                    std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                        first1_.as_pointer(),
                    ));
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, r2_: LvalueRef<std_ranges_single_view_int_ >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        return {
            std_ranges___search_fn :: operator_call_1_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator_int_ptr_int_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind((  this   ).clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r1_ ).clone() ) , ) }   ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_int__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   , pred_ , proj1_ , proj2_ , )
        };
    }
}
thread_local!(
    pub static search_36: Value<std_ranges___search_fn> =
        Rc::new(RefCell::new(<std_ranges___search_fn>::default()));
);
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___
{
    #[offset(0)]
    #[byte_size(32)]
    _M_value: std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
}
impl std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, t_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>, ) { let t_ = t_.const_cast(); std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_5(field_ptr!(this, _M_value), LvalueRef::bind((t_ ).clone() )) ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>, ) { let _a0 = _a0.const_cast(); std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_5(field_ptr!(this, _M_value), LvalueRef::bind(field_ptr!(_a0 , _M_value) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >, ) { let _a0 = _a0.as_pointer(); std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_6(field_ptr!(this, _M_value), RvalueRef::bind(field_ptr!(_a0 , _M_value) )) ;
} pub fn operator_arrow_16 ( this: LvalueRef<Self> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.as_pointer(); return  field_ptr!(this , _M_value)   ;
} pub fn operator_arrow_17 ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.const_cast(); return  field_ptr!(this , _M_value)   ;
} }
impl Default for std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { fn default() -> Self { { std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { _M_value : <std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >::default() , } } } }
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
    pub fn size() -> usize {
        return 1_usize;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ , #[offset(0)] #[byte_size(32)] _M_value : std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ , }
impl std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, t_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >>, ) { let t_ = t_.const_cast(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >::default() ); std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_2(field_ptr!(this, _M_value), LvalueRef::bind((t_ ).clone() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.as_pointer(); return   { std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_10 ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.const_cast(); return   { std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_11 ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn end_7 ( this: LvalueRef<Self> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.as_pointer(); return ( { std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_10 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( 1 ) as isize ) ;
} pub fn end_8 ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.const_cast(); return ( { std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::data_11 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( 1 ) as isize ) ;
} pub fn data_10 ( this: LvalueRef<Self> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.as_pointer(); return   { std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::operator_arrow_16 ( LvalueRef::bind(field_ptr!(this , _M_value) ) , ) }   ;
} pub fn data_11 ( this: LvalueRef<Const<Self>> , ) -> Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let this = this.const_cast(); return   { std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::operator_arrow_17 ( LvalueRef::bind(field_ptr!(this , _M_value) ) , ) }   ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_5(field_ptr!(this, _M_value), LvalueRef::bind(field_ptr!(_a0 , _M_value) )) ;
} pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(field_ptr!(this, _M_value), RvalueRef::bind(field_ptr!(_a0 , _M_value) )) ;
} }
impl Default for std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { fn default() -> Self { { std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ { __base : <std_ranges_view_interface_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >::default() , _M_value : <std_ranges___detail___box_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() , } } } }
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
pub fn operator_eq_35(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_value).read() } == { field!(y_, _M_value).read() };
}
pub fn operator_cmp_37(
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
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_pointer();
        let mut tmp_: std_ranges_iota_view_int__int___Iterator = *this.upgrade().deref();
        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind((this).clone()));
        return tmp_;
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
    pub fn operator_call_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
        e_: LvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_2(__return.clone(), LvalueRef::bind((e_ ).clone() )) ;
        return;
    }
}
thread_local!(
    pub static single_38: Value<std_ranges_views__Single> =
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
    pub static iota_39: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_
{}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {
    pub fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_5: Value<std_ranges_views__Split > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_views__Split :: operator_call_1_class_std_ranges_iota_view_int__int__const_int_ref ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(<std_ranges_views__Split >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , )
        };
        return;
    }
}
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
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Join_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__int__
{}
pub fn operator_bitor_41(
    __return: Ptr<
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
    >,
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ :: operator_call_2_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_42(
    __return: Ptr< std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >,
    r_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    self__: LvalueRef<Const<std_ranges_views__Join>>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    std_ranges_views__Join :: operator_call_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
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
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ {}
thread_local!(
    pub static _S_has_simple_call_op_43: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn _S_noexcept_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref()
    -> bool {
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
    pub fn operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
        r_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(__return.clone(), LvalueRef::bind((r_ ).clone() )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static all_44: Value<std_ranges_views__All> =
        Rc::new(RefCell::new(<std_ranges_views__All>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() );   { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
} pub fn operator_assign_6 ( this: LvalueRef<Self> , val_ : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let val_ : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(val_)) ;
  { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std___cpp2rust_optional_payload_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_construct_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_ ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , _M_payload) ) , RvalueRef ::bind ( val_ .as_pointer() ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_is_engaged ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} pub fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > { let this = this.as_pointer(); return LvalueRef ::bind ( (  { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if   ((other_ ).clone()) != this   {   { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let other_ = other_.as_pointer();   { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ { __base : <std__Optional_base_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { __base : <std__Optional_base_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_
{}
thread_local!(
    static _S_ref_is_glvalue_45: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static _S_ref_is_glvalue_47: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_
{}
impl std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
;
;
{ { return InputIteratorTag ;
} } panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_true_
{}
thread_local!(
    static _S_ref_is_glvalue_49: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn operator_eq_12(
    x_: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({ field!(x_, _M_outer).cloned() } == { field!(y_, _M_outer).cloned() })
        && ({
            operator_eq_29(
                LvalueRef::bind(field_ptr!(x_, _M_inner)),
                LvalueRef::bind(field_ptr!(y_, _M_inner)),
            )
        });
}pub fn iter_move_50 ( i_: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ >>, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
    let i_ = i_.const_cast();
    return {
        std_ranges___imove__IterMove :: operator_call_2_const_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_ref ( LvalueRef::bind(iter_move_0.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (  { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(field_ptr!(i_ , _M_inner) ) , ) }   ).const_cast() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_outer : Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > , #[offset(8)] #[byte_size(32)] _M_inner : std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ , #[offset(40)] #[byte_size(8)] _M_parent : Ptr< std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ > , }
impl std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { fn _M_satisfy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let update_inner_ : Value<FnPtr<fn(LvalueRef<Const<Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > >>,) -> LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ >> > = Rc::new(RefCell::new(lambda! ( { let this_ : Value<Ptr< std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ > > = Rc::new(RefCell::new((this ).clone())) ;
} , | x_: LvalueRef<Const<Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > >>, | -> LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > { let x_ = x_.const_cast(); { return LvalueRef ::bind (  x_.read()  ) ;
} panic!("ub: non-void function does not return a value") } ) )) ;
;
;
let outer_ : Ptr< Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > > = (  { std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::_M_get_outer_3 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ;
;
;
'loop_: while  {  outer_.read()   } != {   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) }    }  { 'for_body: { let inner_ : Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > = (  { (*update_inner_.borrow()) .call ( LvalueRef ::bind ( (outer_ ).clone() ) , ) }   ).as_pointer() ;
;
;
{ temporary!(__tmp_6: Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_6 = Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (inner_ ).clone() ) , ) }   ))); std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_assign_15_struct_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int_____Iterator_0 ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , ) }   } ;
if { temporary!(__tmp_7: Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_7 = Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (inner_ ).clone() ) , ) }   ))); operator_ne_31 ( LvalueRef ::bind ( field_ptr!(this , _M_inner) ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) }   } { ;
return ;
;
} } outer_ .with_mut(|__v| { __v. prefix_inc (); }) ;
} {   { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::reset ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , ) }   ;
} } fn _S_iter_concept ( ) -> ForwardIteratorTag { { { return ForwardIteratorTag ;
} } panic!("ub: non-void function does not return a value") } fn _M_get_outer_3 ( this: LvalueRef<Self> , ) -> LvalueRef<Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > > { let this = this.as_pointer(); { return LvalueRef ::bind ( field_ptr!(this , _M_outer) ) ;
} panic!("ub: non-void function does not return a value") }  fn constructor_1(this: Ptr<Self>, mut parent_: Ptr< std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ > , mut outer_: Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > , ) { field!(this, __base).write(<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_ >::default() ); field!(this, _M_outer).write((outer_ ).clone() ); std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::constructor_1(field_ptr!(this, _M_inner)) ;
field!(this, _M_parent).write((parent_ ).clone() );   { std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::_M_satisfy ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_3(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_______iter_cat_false_ >::default() ); field!(this, _M_outer).write(Ptr::<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__>::null() ); std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_::constructor_1(field_ptr!(this, _M_inner)) ;
field!(this, _M_parent).write(Ptr::<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____>::null() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { let this = this.const_cast(); return   { std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_deref ( LvalueRef::bind((  { std_optional_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator_ :: operator_deref_24 ( LvalueRef::bind(field_ptr!(this , _M_inner) ) , ) }   ).const_cast() ) , ) }   ;
} }
impl IteratorTraits for std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { type DifferenceType = i64 ; type ValueType = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ; type Pointer = () ; type Reference = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ , #[offset(0)] #[byte_size(32)] _M_base : std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ , #[offset(0)] #[byte_size(1)] _M_outer : std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_ , #[offset(0)] #[byte_size(1)] _M_inner : std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_ , }
impl std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, base_: ParameterObject<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >, ) { let base_ = base_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ >::default() ); std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_7(field_ptr!(this, _M_base), RvalueRef::bind((base_ ).clone() )) ;
field!(this, _M_outer).write(<std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_ >::default() ); field!(this, _M_inner).write(<std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_ >::default() ); } pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { let this = this.as_pointer(); { let mut use_const_ : bool =   ( false ) && ( true )   ;
;
;
return { let __v: Value<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::constructor_1(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub fn end_7 ( this: LvalueRef<Self> , ) -> std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ { let this = this.as_pointer(); { return { let __v: Value<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int______Iterator_false_::constructor_1(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(field_ptr!(this, _M_base), LvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_outer).write(field!(_a0, _M_outer).read() ); field!(this, _M_inner).write(field!(_a0, _M_inner).read() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_7(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_outer).write({ (*_a0.upgrade().deref()) . _M_outer  } ); field!(this, _M_inner).write({ (*_a0.upgrade().deref()) . _M_inner  } ); } }
impl Default for std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { fn default() -> Self { { std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ { __base : <std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____ >::default() , _M_base : <std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() , _M_outer : <std_ranges___detail__Absent_std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr___0_ >::default() , _M_inner : <std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ref_ >::default() , } } } }
thread_local!(
    pub static _S_has_simple_call_op_51: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Join {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Join_,
}
impl std_ranges_views__Join {
    pub fn operator_call_1_class_std_ranges_single_view_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____ >,
        r_: LvalueRef<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_8: Value<std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_8, std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___::constructor_6(__tmp_8.as_pointer(), LvalueRef::bind((r_ ).clone() )) )) )
        };
        return;
    }
}
thread_local!(
    pub static join_52: Value<std_ranges_views__Join> =
        Rc::new(RefCell::new(<std_ranges_views__Join>::default()));
);
thread_local!(
    pub static _S_arity_53: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_54: Value<bool> =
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
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        e_: i32,
    ) {
        let r_ = r_.as_pointer();
        let e_: Value<i32> = Rc::new(RefCell::new(e_));
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() );
        field!(this, _M_base).write({
            std_ranges_views__All::operator_call_2_class_std_ranges_iota_view_int__int_(
                LvalueRef::bind(all_44.with(|v| v.as_pointer())),
                RvalueRef::bind((r_).clone()),
            )
        });
        field!(this, _M_pattern).write({
            std_ranges_views__Single::operator_call_1_int(
                LvalueRef::bind(single_38.with(|v| v.as_pointer())),
                RvalueRef::bind(e_.as_pointer()),
            )
        });
        field!(this, _M_cached_begin).write(<std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() );
    }
}
pub fn operator_eq_30(
    x_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>,
    y_: LvalueRef<Const<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        operator_eq_35(
            LvalueRef::bind(field_ptr!(x_, _M_cur)),
            LvalueRef::bind(field_ptr!(y_, _M_cur)),
        )
    }) && ({ field!(x_, _M_trailing_empty).read() as i32 } == {
        field!(y_, _M_trailing_empty).read() as i32
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > , #[offset(8)] #[byte_size(4)] _M_cur : std_ranges_iota_view_int__int___Iterator , #[offset(12)] #[byte_size(8)] _M_next : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , #[offset(20)] _M_trailing_empty : bool , }
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_parent).write(Ptr::<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >::null());
        field!(this, _M_cur).write(<std_ranges_iota_view_int__int___Iterator>::default());
        std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_1(field_ptr!(this, _M_next)) ;
        field!(this, _M_trailing_empty).write(false);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut parent_: Ptr<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
        mut current_: std_ranges_iota_view_int__int___Iterator,
        mut next_: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_,
    ) {
        field!(this, _M_parent).write((parent_).clone());
        field!(this, _M_cur).write(current_);
        field!(this, _M_next).write(next_);
        field!(this, _M_trailing_empty).write(false);
    }    pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), field!(this , _M_cur).read() ,   { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(field_ptr!(this , _M_next) ) , ) }   ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >{
        let this = this.as_pointer();
        MoveAssignable::move_assign((field_ptr!(this , _M_cur) ).bind_lvalue(), ((Rc::new(RefCell::new(  { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(field_ptr!(this , _M_next) ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
        if {
            temporary!(__tmp_9: Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , )
                    }))
                );
                operator_eq_35(
                    LvalueRef::bind(field_ptr!(this, _M_cur)),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            })
        } {
            MoveAssignable::move_assign((field_ptr!(this , _M_cur) ).bind_lvalue(), ((Rc::new(RefCell::new(  { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(field_ptr!(this , _M_next) ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
            if {
                temporary!(__tmp_10: Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_10 = Rc::new(RefCell::new({
                            std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , )
                        }))
                    );
                    operator_eq_35(
                        LvalueRef::bind(field_ptr!(this, _M_cur)),
                        LvalueRef::bind(__tmp_10.as_pointer()),
                    )
                }
            } {
                field!(this, _M_trailing_empty).write(true);
                let __rhs = {
                    let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), field!(this , _M_cur).read() , field!(this , _M_cur).read() ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                field!(this, _M_next).write(__rhs);
            } else {
                let __rhs = {
                    std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::_M_find_next ( LvalueRef::bind(field!(this , _M_parent).cloned() ) , field!(this , _M_cur).read() , )
                };
                field!(this, _M_next).write(__rhs);
            }
        } else {
            field!(this, _M_trailing_empty).write(false);
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.as_pointer();
        let mut tmp_ : std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator = (  * this .upgrade().deref()   ).clone() ;
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_inc_5 ( LvalueRef::bind((this ).clone()) , ) ;
        return tmp_;
    }
}
impl IteratorTraits
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel
{
    #[offset(0)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
}
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel
{
    fn default() -> Self {
        {
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Sentinel { _M_end : <std_ranges_iota_view_int__int___Iterator >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ , #[offset(0)] #[byte_size(8)] _M_base : std_ranges_iota_view_int__int_ , #[offset(8)] #[byte_size(4)] _M_pattern : std_ranges_single_view_int_ , #[offset(16)] #[byte_size(16)] _M_cached_begin : std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , }
impl std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn begin(
        this: LvalueRef<Self>,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.as_pointer();
        if !({
            std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::to_bool ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , )
        }) {
            std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ :: operator_assign_6 ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) ,   { std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::_M_find_next ( LvalueRef::bind(this.clone()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , ) }   , ) ;
        }
        return {
            let __v: Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , {  *(  { std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ :: operator_deref_8 ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   ).as_pointer().upgrade().deref()   }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end(
        this: LvalueRef<Self>,
    ) -> std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
    {
        let this = this.as_pointer();
        {
            return {
                let __v: Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , { let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_1(__v.as_pointer()) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn _M_find_next ( this: LvalueRef<Self> , mut it_ : std_ranges_iota_view_int__int___Iterator , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_pointer();
        let __decomp_56 : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new({ temporary!(__tmp_11: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = search_36.with(|v| v.as_pointer()) ; temporary!(__tmp_11, std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__tmp_11.as_pointer(), it_ ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ); std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__class_std_ranges_single_view_int__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_pattern) ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } )) ;
        let __b: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new({
            get_33(RvalueRef::bind(__decomp_56.as_pointer()))
        }));
        let __e: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new({
            get_34(RvalueRef::bind(__decomp_56.as_pointer()))
        }));
        if {
            temporary!(__tmp_12: Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new({
                        std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                    }))
                );
                operator_eq_35(
                    LvalueRef::bind(__b.as_pointer()),
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            })) && ({
                std_ranges___access__Empty::operator_call_2_class_std_ranges_single_view_int__ref(
                    LvalueRef::bind(empty_11.with(|v| v.as_pointer())),
                    LvalueRef::bind(field_ptr!(this, _M_pattern)),
                )
            })
        } {
            std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                __b.as_pointer(),
            ));
            std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                __e.as_pointer(),
            ));
        }
        return {
            let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), {  *__b.borrow()   }, {  *__e.borrow()   }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        field!(this, _M_base).write(field!(_a0, _M_base).read());
        field!(this, _M_pattern).write(field!(_a0, _M_pattern).read());
        std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::constructor_2(field_ptr!(this, _M_cached_begin), LvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, _M_base).write({ (*_a0.upgrade().deref())._M_base });
        field!(this, _M_pattern).write({ (*_a0.upgrade().deref())._M_pattern });
        std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
    }
}
impl Default
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__
{
    fn default() -> Self {
        {
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ { __base : <std_ranges_view_interface_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ >::default() , _M_base : <std_ranges_iota_view_int__int_ >::default() , _M_pattern : <std_ranges_single_view_int_ >::default() , _M_cached_begin : <std_ranges___detail___non_propagating_cache_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() , }
        }
    }
}
thread_local!(
    pub static _S_arity_57: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_58: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn operator_call_1_class_std_ranges_iota_view_int__int__const_int_ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        >,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        f_: LvalueRef<Const<i32>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::constructor_3_1(__return.clone(), RvalueRef::bind((r_ ).clone() ),  f_.read()  ) ;
        return;
    }
}
thread_local!(
    pub static split_59: Value<std_ranges_views__Split> =
        Rc::new(RefCell::new(<std_ranges_views__Split>::default()));
);
thread_local!(
    pub static elements_60: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_61: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        r,
        std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        |r| {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<std_ranges_iota_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_16: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_13 = Rc::new(RefCell::new({
                        temporary!(__tmp_14 = Rc::new(RefCell::new(0)));
                        temporary!(__tmp_15 = Rc::new(RefCell::new(5)));
                        std_ranges_views__Iota::operator_call_2_int_int(
                            LvalueRef::bind(iota_39.with(|v| v.as_pointer())),
                            RvalueRef::bind(__tmp_14.as_pointer()),
                            RvalueRef::bind(__tmp_15.as_pointer()),
                        )
                    }))
                );
                temporary!(
                    __tmp_16 = Rc::new(RefCell::new({
                        temporary!(__tmp_17 = Rc::new(RefCell::new(1)));
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(split_59.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , )
                    }))
                );
                operator_bitor_41(
                    r.clone(),
                    RvalueRef::bind(__tmp_13.as_pointer()),
                    RvalueRef::bind(__tmp_16.as_pointer()),
                )
            }
        }
    );
    object!(s,  std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___  , |s| std_ranges_views__Single :: operator_call_1_class_std_ranges_split_view_class_std_ranges_iota_view_int__int___class_std_ranges_single_view_int____ref ( LvalueRef::bind(single_38.with(|v| v.as_pointer()) ) , s.clone() , LvalueRef ::bind ( r .as_pointer() ) , ) );
    object!(j,  std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____  , |j| operator_bitor_42 ( j.clone() , LvalueRef ::bind ( s .as_pointer() ) , LvalueRef ::bind ( join_52.with(|v| v.as_pointer()) ) , ) );
    let f : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(  { std_ranges_view_interface_std_ranges_join_view_std_ranges_single_view_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int_____::front_16 ( LvalueRef::bind(field_ptr!(j .as_pointer() , __base) ) , ) }   )) ;
    {
        temporary!(__tmp_18: Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            std_ranges_iota_view_int__int___Iterator::operator_deref(LvalueRef::bind(temporary!(
                __tmp_18 = Rc::new(RefCell::new({
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(f .as_pointer() ) , )
                }))
            )))
        })
    };
    {
        temporary!(__tmp_19: Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__,
        > = {
            temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<std_ranges_iota_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Split__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19, {
                temporary!(
                    __tmp_20 = Rc::new(RefCell::new({
                        temporary!(__tmp_21 = Rc::new(RefCell::new(0)));
                        temporary!(__tmp_22 = Rc::new(RefCell::new(9)));
                        std_ranges_views__Iota::operator_call_2_int_int(
                            LvalueRef::bind(iota_39.with(|v| v.as_pointer())),
                            RvalueRef::bind(__tmp_21.as_pointer()),
                            RvalueRef::bind(__tmp_22.as_pointer()),
                        )
                    }))
                );
                temporary!(
                    __tmp_23 = Rc::new(RefCell::new({
                        temporary!(__tmp_24 = Rc::new(RefCell::new(4)));
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(split_59.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , )
                    }))
                );
                operator_bitor_41(
                    __tmp_19.as_pointer(),
                    RvalueRef::bind(__tmp_20.as_pointer()),
                    RvalueRef::bind(__tmp_23.as_pointer()),
                )
            })
        };
        let __begin1 : Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator > = Rc::new(RefCell::new(  { std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::begin ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator > = Rc::new(RefCell::new(  { std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int__::end ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_30(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let part : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(  { std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   )) ;
                {
                    let __begin2: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(
                        RefCell::new({
                            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(part .as_pointer() ) , )
                        }),
                    );
                    let __end2: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(
                        RefCell::new({
                            std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(part .as_pointer() ) , )
                        }),
                    );
                    'loop_: while !({
                        operator_eq_35(
                            LvalueRef::bind(__begin2.as_pointer()),
                            LvalueRef::bind(__end2.as_pointer()),
                        )
                    }) {
                        'for_body: {
                            let mut i: i32 = {
                                std_ranges_iota_view_int__int___Iterator::operator_deref(
                                    LvalueRef::bind(__begin2.as_pointer()),
                                )
                            };
                            printf!(b"%d ", i);
                        }
                        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
                            __begin2.as_pointer(),
                        ));
                    }
                }
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"|")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => __bytes.len() as i32,
                        false => -1,
                    }
                };
            }
            std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator :: operator_inc_5 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    0
}
pub fn raw_address_62(
    object: LvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_20(
    mut location : Ptr< std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
    args: RvalueRef<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >,
) -> Ptr<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator>
{
    let args = args.as_pointer();
    {
        return {
            let __p = (  { raw_address_62 ( LvalueRef ::bind ( (location ).clone() ) , ) }   ).reinterpret_cast::<std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator >();
            (__p.clone()).write((*args.upgrade().deref()).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type IndirectionResult = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;    fn indirection ( a: LvalueRef<Const<Self >>, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_5(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_6(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std_ranges_iota_view_int__int___Iterator {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_ranges_iota_view_int__int___Iterator {
    type IndirectionResult = i32;
    fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_5(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_ranges_iota_view_int__int___Iterator {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int____Iterator
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_ranges_iota_view_int__int___Iterator {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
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
pub struct std_in_place_index_t_0_;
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
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_::copy_assign is never defined") } }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_ranges___detail___non_propagating_cache_std_ranges_split_view_std_ranges_iota_view_int__int___std_ranges_single_view_int___ptr_::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = iter_move_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = disable_sized_range_5.with(|_| ());
    let _ = disable_sized_range_6.with(|_| ());
    let _ = enable_borrowed_range_7.with(|_| ());
    let _ = begin_8.with(|_| ());
    let _ = end_9.with(|_| ());
    let _ = size_10.with(|_| ());
    let _ = empty_11.with(|_| ());
    let _ = enable_view_13.with(|_| ());
    let _ = enable_view_14.with(|_| ());
    let _ = enable_view_15.with(|_| ());
    let _ = enable_view_16.with(|_| ());
    let _ = advance_17.with(|_| ());
    let _ = prev_18.with(|_| ());
    let _ = trivial__22.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_23.with(|_| ());
    let _ = _S_store_size_32.with(|_| ());
    let _ = search_36.with(|_| ());
    let _ = single_38.with(|_| ());
    let _ = iota_39.with(|_| ());
    let _ = _S_has_simple_call_op_43.with(|_| ());
    let _ = all_44.with(|_| ());
    let _ = _S_ref_is_glvalue_45.with(|_| ());
    let _ = _S_ref_is_glvalue_47.with(|_| ());
    let _ = _S_ref_is_glvalue_49.with(|_| ());
    let _ = _S_has_simple_call_op_51.with(|_| ());
    let _ = join_52.with(|_| ());
    let _ = _S_arity_53.with(|_| ());
    let _ = _S_has_simple_extra_args_54.with(|_| ());
    let _ = _S_arity_57.with(|_| ());
    let _ = _S_has_simple_extra_args_58.with(|_| ());
    let _ = split_59.with(|_| ());
    let _ = elements_60.with(|_| ());
    let _ = elements_61.with(|_| ());
}
