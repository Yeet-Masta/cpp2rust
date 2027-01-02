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
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
}
impl std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
    ) {
        field!(this, base_).write(base);
    }
    pub fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        return field!(this, base_).read();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        let position: Value<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> =
            Rc::new(RefCell::new(field!(this, base_).read()));
        std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_dec_8(
            LvalueRef::bind(position.as_pointer()),
        );
        return {
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_deref(
                LvalueRef::bind(position.as_pointer()),
            )
        };
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_>
    {
        let this = this.as_pointer();
        std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_dec_8(
            LvalueRef::bind(field_ptr!(this, base_)),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: i128,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        return {
            let __v: Value<
                std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_2(__v.as_pointer(),   { operator_sub_0 ( field!(this , base_).read() , n , ) }   ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits
    for std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    type DifferenceType = i128;
    type ValueType = u64;
    type Pointer = ();
    type Reference = u64;
    type IteratorCategory = OutputIteratorTag;
}
pub fn operator_eq_1(
    a: LvalueRef<
        Const<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::base ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::base ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_2(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        }
    };
}
pub fn make_reverse_iterator_3(
    mut it: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    return {
        let __v: Value<
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_2(__v.as_pointer(), it ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_index_4: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static disable_sized_range_5: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_6: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long__unsigned_long_::begin(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long_>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long__unsigned_long_::begin(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
        >,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::begin_7 ( LvalueRef::bind((t_ ).clone()) , )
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
    fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long__unsigned_long_::end_9(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long_>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long__unsigned_long_::end_9(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
        >,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::end_9 ( LvalueRef::bind((t_ ).clone()) , )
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
    fn _S_noexcept_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long__unsigned_long_::size(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long_>>,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_iota_view_unsigned_long__unsigned_long_::size(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::size_10 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            Const<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
        >,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::size_11 ( LvalueRef::bind((t_ ).clone()) , )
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
thread_local!(
    pub static begin_7: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_8: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_9: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_10: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____
{}
thread_local!(
    pub static enable_view_11: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
thread_local!(
    pub static enable_view_12: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_13: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
thread_local!(
    pub static distance_14: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_15: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>,
}
impl std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { value : Ptr::<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ , }
impl std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn _M_reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, _M_payload), _M_payload), value)
            .cloned()
            .delete();
        field!(field!(field!(this, _M_payload), _M_payload), value).write(Ptr::<
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
        >::null());
        field!(field!(this, _M_payload), _M_engaged).write(false);
    }
}
impl Destructible
    for std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, _M_payload), _M_payload), value)
            .cloned()
            .delete();
    }
}
impl Default for std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
    fn default() -> Self {
        {
            std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , }
        }
    }
}
thread_local!(
    pub static __is_span_16: Value<bool> = Rc::new(RefCell::new(false));
);
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_unsigned_long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel {
    #[offset(0)]
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel {
    fn default() -> Self {
        { std_ranges_iota_view_unsigned_long__unsigned_long___Sentinel { _M_bound: 0_u64 } }
    }
}
pub fn operator_eq_2(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_value).read() } == { field!(y_, _M_value).read() };
}
pub fn operator_cmp_17(
    x_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_value).read()),
        &(field!(y_, _M_value).read()),
    ));
}
pub fn operator_sub_0(
    i_: std_ranges_iota_view_unsigned_long__unsigned_long___Iterator,
    mut n_: i128,
) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    let i_: Value<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> =
        Rc::new(RefCell::new(i_));
    std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::operator_sub_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return *i_.borrow();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_unsigned_long_,
    #[offset(0)]
    _M_value: u64,
}
impl std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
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
            .write(<std_ranges___detail___iota_view_iter_cat_unsigned_long_>::default());
        field!(this, _M_value).write(value_);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return field!(this, _M_value).read();
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> {
        let this = this.as_pointer();
        field!(this, _M_value).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n_: i128,
    ) -> LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> {
        let this = this.as_pointer();
        {
            if n_ >= 0_i128 {
                field!(this, _M_value)
                    .write({ (field!(this, _M_value).read()).wrapping_sub(n_ as u64) });
            } else {
                field!(this, _M_value)
                    .write({ (field!(this, _M_value).read()).wrapping_add(-n_ as u64) });
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    type DifferenceType = i128;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
impl Default for std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
    fn default() -> Self {
        {
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_unsigned_long_>::default(),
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
pub struct std_ranges_iota_view_unsigned_long__unsigned_long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__,
    #[offset(0)]
    _M_value: u64,
    #[offset(8)]
    _M_bound: u64,
}
impl std_ranges_iota_view_unsigned_long__unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: u64, mut bound_: u64) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__ >::default() );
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
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_value).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_unsigned_long__unsigned_long___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_unsigned_long__unsigned_long___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        {
            return (field!(this, _M_bound).read()).wrapping_sub(field!(this, _M_value).read());
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_ranges_iota_view_unsigned_long__unsigned_long_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_unsigned_long__unsigned_long_ { __base : <std_ranges_view_interface_std_ranges_iota_view_unsigned_long__unsigned_long__ >::default() , _M_value : 0_u64 , _M_bound : 0_u64 , }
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
    pub fn operator_call_2_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<u64>,
        f_: RvalueRef<u64>,
    ) -> std_ranges_iota_view_unsigned_long__unsigned_long_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        let f_ = f_.as_pointer();
        return {
            let __v: Value<std_ranges_iota_view_unsigned_long__unsigned_long_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_unsigned_long__unsigned_long_::constructor_3(
                __v.as_pointer(),
                e_.read(),
                f_.read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static iota_18: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_
{}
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
    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long___ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ >, ) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_2: Value<std_ranges_views__Take > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__Take :: operator_call_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long______int128 ( LvalueRef::bind(temporary!(__tmp_2 = Rc::new(RefCell::new(<std_ranges_views__Take >::default() )))) , RvalueRef ::bind ( (r_ ).clone() ) ,   field!(this , _M_arg).read() as i128   , )
            }
        };
    }
}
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
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{}
pub fn operator_bitor_20(
    r_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) -> std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return {
        std_ranges_views__Reverse :: operator_call_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_21(
    r_: RvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___
{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long___ ( LvalueRef::bind((self__ ).clone()) , RvalueRef ::bind ( (r_ ).clone() ) , )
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
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_,
}
impl std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() );   { std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if   ((other_ ).clone()) != this   {   { std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ > { let this = this.as_pointer(); let other_ = other_.as_pointer();   { std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { __base : <std__Optional_base_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ { #[offset(0)] #[byte_size(16)] pub __base : std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ , }
impl std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_::constructor_3(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__
{
    fn default() -> Self {
        {
            std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long__ { __base : <std_ranges___detail___non_propagating_cache_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____ , #[offset(0)] #[byte_size(16)] _M_base : std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ , #[offset(16)] _M_count : i128 , }
impl std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ , mut count_: i128 , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____ >::default() ); field!(this, _M_base).write(base_ ); field!(this, _M_count).write(count_ ); } pub fn begin_6 ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { let this = this.const_cast(); { { return   { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref ( LvalueRef::bind(begin_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ;
} } panic!("ub: non-void function does not return a value") } pub fn end_8 ( this: LvalueRef<Const<Self>> , ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ { let this = this.const_cast(); { { return { temporary!(__tmp_3: Value<std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ :: operator_add ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref ( LvalueRef::bind(begin_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   )))) ,   ( { std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::size_10 ( LvalueRef::bind(this.clone()) , ) } ) as i128   , ) }   } ;
} } panic!("ub: non-void function does not return a value") } pub fn size_10 ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); let mut n_ : u64 =   { std_ranges___access__Size :: operator_call_2_const_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long____ref ( LvalueRef::bind(size_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ;
;
;
return libcc2rs::min( n_  ,    field!(this , _M_count).read() as u64    ) ;
} }
impl Default for std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { fn default() -> Self { { std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ { __base : <std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long____ >::default() , _M_base : <std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ >::default() , _M_count : 0_i128 , } } } }
thread_local!(
    pub static __is_empty_view_22: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_basic_string_view_23: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_iota_view_24: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_repeat_view_25: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_arity_26: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_27: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn operator_call_1_class_std_ranges_reverse_view_class_std_ranges_iota_view_unsigned_long__unsigned_long______int128 ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ >, mut n_ : i128 , ) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                {
                    return {
                        let __v: Value<std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::constructor_2(__v.as_pointer(), {  *r_.upgrade().deref()   }, n_ ) ;
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static take_28: Value<std_ranges_views__Take> =
        Rc::new(RefCell::new(<std_ranges_views__Take>::default()));
);
thread_local!(
    static _S_needs_cached_begin_29: Value<bool> =
        Rc::new(RefCell::new((!(true)) && (!((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ , #[offset(0)] #[byte_size(16)] _M_base : std_ranges_iota_view_unsigned_long__unsigned_long_ , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_ , }
impl std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut r_: std_ranges_iota_view_unsigned_long__unsigned_long_,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ >::default() );
        field!(this, _M_base).write(r_);
        field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_ >::default() );
    }
    pub fn begin_6(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_pointer();
        return {
            make_reverse_iterator_3({
                std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(end_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
            })
        };
    }
    pub fn begin_7(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        return {
            make_reverse_iterator_3({
                std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(end_8.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
            })
        };
    }
    pub fn end_8(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.as_pointer();
        return {
            make_reverse_iterator_3({
                std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(begin_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
            })
        };
    }
    pub fn end_9(
        this: LvalueRef<Const<Self>>,
    ) -> std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ {
        let this = this.const_cast();
        return {
            make_reverse_iterator_3({
                std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(begin_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
            })
        };
    }
    pub fn size_10(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return {
            std_ranges___access__Size :: operator_call_2_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(size_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
        };
    }
    pub fn size_11(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return {
            std_ranges___access__Size :: operator_call_2_const_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref ( LvalueRef::bind(size_9.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
        };
    }
}
impl Default for std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
    fn default() -> Self {
        {
            std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ { __base : <std_ranges_view_interface_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ >::default() , _M_base : <std_ranges_iota_view_unsigned_long__unsigned_long_ >::default() , _M_cached_begin : <std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_iota_view_unsigned_long__unsigned_long____0_ >::default() , }
        }
    }
}
thread_local!(
    pub static __is_reversible_subrange_30: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_reverse_view_31: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_has_simple_call_op_32: Value<bool> = Rc::new(RefCell::new(true));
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
impl std_ranges_views__Reverse {
    pub fn operator_call_1_class_std_ranges_iota_view_unsigned_long__unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_iota_view_unsigned_long__unsigned_long_>,
    ) -> std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<
                        std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__,
                    > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__::constructor_2(__v.as_pointer(), {  *r_.upgrade().deref()   }) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static reverse_33: Value<std_ranges_views__Reverse> =
        Rc::new(RefCell::new(<std_ranges_views__Reverse>::default()));
);
thread_local!(
    pub static elements_34: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
thread_local!(
    pub static elements_35: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<std_ranges_iota_view_unsigned_long__unsigned_long_> = Rc::new(RefCell::new({
        temporary!(__tmp_4: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4 = Rc::new(RefCell::new(0_usize as u64)));
            temporary!(__tmp_5 = Rc::new(RefCell::new(5_usize as u64)));
            std_ranges_views__Iota::operator_call_2_unsigned_long_unsigned_long(
                LvalueRef::bind(iota_18.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_4.as_pointer()),
                RvalueRef::bind(__tmp_5.as_pointer()),
            )
        }
    }));
    const _: () = assert!(true, "std::weakly_incrementable<I>");;
    const _: () = assert!(true, "std::input_iterator<I>");;
    const _: () = assert!(true, "std::sentinel_for<I, I>");;
    const _: () = assert!(true, "std::ranges::view<R>");;
    const _: () = assert!(true, "std::ranges::range<R>");;
    {
        temporary!(__tmp_6: Value<std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___ > = { temporary!(__tmp_7: Value<std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_8: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_6 = Rc::new(RefCell::new(  { temporary!(__tmp_7 = Rc::new(RefCell::new(  { operator_bitor_20 ( LvalueRef ::bind ( v .as_pointer() ) , LvalueRef ::bind ( reverse_33.with(|v| v.as_pointer()) ) , ) }   ))); temporary!(__tmp_8 = Rc::new(RefCell::new(  { temporary!(__tmp_9 = Rc::new(RefCell::new(2 ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(take_28.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , ) }   ))); operator_bitor_21 ( RvalueRef ::bind ( __tmp_7.as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , ) }   ))) } ;
        let __begin1: Value<
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_,
        > = Rc::new(RefCell::new({
            std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::begin_6 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        let __end1: Value<
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_,
        > = Rc::new(RefCell::new({
            std_ranges_take_view_std_ranges_reverse_view_std_ranges_iota_view_unsigned_long__unsigned_long___::end_8 ( LvalueRef::bind((__range1 ).clone()) , )
        }));
        'loop_: while !({
            operator_eq_1(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut i: usize = ({
                    std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }) as usize;
                printf!(b"%zu ", i);
            }
            std_reverse_iterator_std_ranges_iota_view_unsigned_long__unsigned_long___Iterator_ :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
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
pub struct std_ranges_views__Elements_1_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_4.with(|_| ());
    let _ = disable_sized_range_5.with(|_| ());
    let _ = disable_sized_range_6.with(|_| ());
    let _ = begin_7.with(|_| ());
    let _ = end_8.with(|_| ());
    let _ = size_9.with(|_| ());
    let _ = empty_10.with(|_| ());
    let _ = enable_view_11.with(|_| ());
    let _ = enable_view_12.with(|_| ());
    let _ = advance_13.with(|_| ());
    let _ = distance_14.with(|_| ());
    let _ = prev_15.with(|_| ());
    let _ = __is_span_16.with(|_| ());
    let _ = iota_18.with(|_| ());
    let _ = __is_empty_view_22.with(|_| ());
    let _ = __is_basic_string_view_23.with(|_| ());
    let _ = __is_iota_view_24.with(|_| ());
    let _ = __is_repeat_view_25.with(|_| ());
    let _ = _S_arity_26.with(|_| ());
    let _ = _S_has_simple_extra_args_27.with(|_| ());
    let _ = take_28.with(|_| ());
    let _ = _S_needs_cached_begin_29.with(|_| ());
    let _ = __is_reversible_subrange_30.with(|_| ());
    let _ = __is_reverse_view_31.with(|_| ());
    let _ = _S_has_simple_call_op_32.with(|_| ());
    let _ = reverse_33.with(|_| ());
    let _ = elements_34.with(|_| ());
    let _ = elements_35.with(|_| ());
}
