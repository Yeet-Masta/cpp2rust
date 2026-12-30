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
#[byte_size(4)]
pub struct p13_derived_to_base_data_member_LacksValue {
    #[offset(0)]
    pub own: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p13_derived_to_base_data_member_AddsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p13_derived_to_base_data_member_LacksValue,
    #[offset(4)]
    pub value: i32,
}
impl Upcast<p13_derived_to_base_data_member_LacksValue>
    for p13_derived_to_base_data_member_AddsValue
{
    fn upcast(
        __p: Ptr<p13_derived_to_base_data_member_AddsValue>,
    ) -> Ptr<p13_derived_to_base_data_member_LacksValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p13_derived_to_base_data_member_AddsValue>
    for p13_derived_to_base_data_member_LacksValue
{
    fn downcast(
        __p: Ptr<p13_derived_to_base_data_member_LacksValue>,
    ) -> Ptr<p13_derived_to_base_data_member_AddsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p13_derived_to_base_data_member_AddsValue>(offset_of_field!(
                p13_derived_to_base_data_member_AddsValue,
                __base
            ))
        })
    }
}
pub fn test_0() {
    let mut pm: DataMemberPointer = (DataMemberPointer::from_offset(offset_of_field!(
        p13_derived_to_base_data_member_AddsValue,
        value
    ) as isize))
    .convert(-((offset_of_field!(p13_derived_to_base_data_member_AddsValue, __base)) as isize));
    let obj: Value<p13_derived_to_base_data_member_AddsValue> = Rc::new(RefCell::new(
        <p13_derived_to_base_data_member_AddsValue>::default(),
    ));
    (*obj.borrow_mut()).__base.own = 1;
    (*obj.borrow_mut()).value = 2;
    let base: Ptr<p13_derived_to_base_data_member_LacksValue> =
        field_ptr!(obj.as_pointer(), __base);
    assert!((((base).member::<i32>(pm).read()) == 2));
    (base).member::<i32>(pm).write(3);
    assert!(({ (*obj.borrow()).value } == 3));
    assert!(({ { (*obj.borrow()).__base }.own } == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p13_derived_to_base_member_function_LacksIncrement {
    #[offset(0)]
    pub own: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p13_derived_to_base_member_function_AddsIncrement {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p13_derived_to_base_member_function_LacksIncrement,
    #[offset(4)]
    pub value: i32,
}
impl Upcast<p13_derived_to_base_member_function_LacksIncrement>
    for p13_derived_to_base_member_function_AddsIncrement
{
    fn upcast(
        __p: Ptr<p13_derived_to_base_member_function_AddsIncrement>,
    ) -> Ptr<p13_derived_to_base_member_function_LacksIncrement> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p13_derived_to_base_member_function_AddsIncrement>
    for p13_derived_to_base_member_function_LacksIncrement
{
    fn downcast(
        __p: Ptr<p13_derived_to_base_member_function_LacksIncrement>,
    ) -> Ptr<p13_derived_to_base_member_function_AddsIncrement> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p13_derived_to_base_member_function_AddsIncrement>(offset_of_field!(
                p13_derived_to_base_member_function_AddsIncrement,
                __base
            ))
        })
    }
}
impl p13_derived_to_base_member_function_AddsIncrement {
    pub fn increment(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, value).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
pub fn test_1() {
    let mut pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p13_derived_to_base_member_function_LacksIncrement>)>,
    > = (MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p13_derived_to_base_member_function_AddsIncrement>),
    >::new(
        p13_derived_to_base_member_function_AddsIncrement::increment,
    )))
    .with_object(
        |__this: LvalueRef<p13_derived_to_base_member_function_LacksIncrement>| {
            LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<p13_derived_to_base_member_function_AddsIncrement>(
                        offset_of_field!(p13_derived_to_base_member_function_AddsIncrement, __base),
                    ),
            )
        },
        -((offset_of_field!(p13_derived_to_base_member_function_AddsIncrement, __base)) as isize),
    );
    let obj: Value<p13_derived_to_base_member_function_AddsIncrement> = Rc::new(RefCell::new(
        <p13_derived_to_base_member_function_AddsIncrement>::default(),
    ));
    (*obj.borrow_mut()).__base.own = 1;
    (*obj.borrow_mut()).value = 2;
    let base: Ptr<p13_derived_to_base_member_function_LacksIncrement> =
        field_ptr!(obj.as_pointer(), __base);
    ({ pmf.call(LvalueRef::bind((base).clone())) });
    assert!(({ (*obj.borrow()).value } == 3));
    assert!(({ { (*obj.borrow()).__base }.own } == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p13_null_converts_to_null_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p13_null_converts_to_null_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p13_null_converts_to_null_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p13_null_converts_to_null_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p13_null_converts_to_null_DeclaresValue,
}
impl Upcast<p13_null_converts_to_null_Precedes> for p13_null_converts_to_null_InheritsValue {
    fn upcast(
        __p: Ptr<p13_null_converts_to_null_InheritsValue>,
    ) -> Ptr<p13_null_converts_to_null_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p13_null_converts_to_null_InheritsValue> for p13_null_converts_to_null_Precedes {
    fn downcast(
        __p: Ptr<p13_null_converts_to_null_Precedes>,
    ) -> Ptr<p13_null_converts_to_null_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p13_null_converts_to_null_InheritsValue>(offset_of_field!(
                p13_null_converts_to_null_InheritsValue,
                __base
            ))
        })
    }
}
impl Upcast<p13_null_converts_to_null_DeclaresValue> for p13_null_converts_to_null_InheritsValue {
    fn upcast(
        __p: Ptr<p13_null_converts_to_null_InheritsValue>,
    ) -> Ptr<p13_null_converts_to_null_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p13_null_converts_to_null_InheritsValue> for p13_null_converts_to_null_DeclaresValue {
    fn downcast(
        __p: Ptr<p13_null_converts_to_null_DeclaresValue>,
    ) -> Ptr<p13_null_converts_to_null_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p13_null_converts_to_null_InheritsValue>(offset_of_field!(
                p13_null_converts_to_null_InheritsValue,
                __base_1
            ))
        })
    }
}
pub fn test_2() {
    let mut derived_pm: DataMemberPointer = DataMemberPointer::null();
    let mut base_pm: DataMemberPointer = (derived_pm)
        .convert(-((offset_of_field!(p13_null_converts_to_null_InheritsValue, __base_1)) as isize));
    assert!(((base_pm).is_null()));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p13_round_trip_yields_original_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p13_round_trip_yields_original_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p13_round_trip_yields_original_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p13_round_trip_yields_original_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p13_round_trip_yields_original_DeclaresValue,
}
impl Upcast<p13_round_trip_yields_original_Precedes>
    for p13_round_trip_yields_original_InheritsValue
{
    fn upcast(
        __p: Ptr<p13_round_trip_yields_original_InheritsValue>,
    ) -> Ptr<p13_round_trip_yields_original_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p13_round_trip_yields_original_InheritsValue>
    for p13_round_trip_yields_original_Precedes
{
    fn downcast(
        __p: Ptr<p13_round_trip_yields_original_Precedes>,
    ) -> Ptr<p13_round_trip_yields_original_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p13_round_trip_yields_original_InheritsValue>(offset_of_field!(
                p13_round_trip_yields_original_InheritsValue,
                __base
            ))
        })
    }
}
impl Upcast<p13_round_trip_yields_original_DeclaresValue>
    for p13_round_trip_yields_original_InheritsValue
{
    fn upcast(
        __p: Ptr<p13_round_trip_yields_original_InheritsValue>,
    ) -> Ptr<p13_round_trip_yields_original_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p13_round_trip_yields_original_InheritsValue>
    for p13_round_trip_yields_original_DeclaresValue
{
    fn downcast(
        __p: Ptr<p13_round_trip_yields_original_DeclaresValue>,
    ) -> Ptr<p13_round_trip_yields_original_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p13_round_trip_yields_original_InheritsValue>(offset_of_field!(
                p13_round_trip_yields_original_InheritsValue,
                __base_1
            ))
        })
    }
}
pub fn test_3() {
    let mut derived_pm: DataMemberPointer = (DataMemberPointer::from_offset(offset_of_field!(
        p13_round_trip_yields_original_DeclaresValue,
        value
    ) as isize))
    .convert(((offset_of_field!(p13_round_trip_yields_original_InheritsValue, __base_1)) as isize));
    let mut base_pm: DataMemberPointer = (derived_pm).convert(
        -((offset_of_field!(p13_round_trip_yields_original_InheritsValue, __base_1)) as isize),
    );
    assert!(
        (base_pm
            == DataMemberPointer::from_offset(offset_of_field!(
                p13_round_trip_yields_original_DeclaresValue,
                value
            ) as isize))
    );
    let obj: Value<p13_round_trip_yields_original_DeclaresValue> =
        Rc::new(RefCell::new(p13_round_trip_yields_original_DeclaresValue {
            value: 2,
        }));
    assert!((((obj.as_pointer()).member::<i32>(base_pm).read()) == 2));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
