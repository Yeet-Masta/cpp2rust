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
pub struct p13_derived_to_base_data_member_LacksValue {
    pub own: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_derived_to_base_data_member_AddsValue {
    pub __base: p13_derived_to_base_data_member_LacksValue,
    pub value: i32,
}
impl Upcast<p13_derived_to_base_data_member_LacksValue>
    for p13_derived_to_base_data_member_AddsValue
{
    unsafe fn upcast(
        __p: *mut p13_derived_to_base_data_member_AddsValue,
    ) -> *mut p13_derived_to_base_data_member_LacksValue {
        (base_ptr!(__p, __base) as *mut p13_derived_to_base_data_member_LacksValue)
    }
}
impl Downcast<p13_derived_to_base_data_member_AddsValue>
    for p13_derived_to_base_data_member_LacksValue
{
    unsafe fn downcast(
        __p: *mut p13_derived_to_base_data_member_LacksValue,
    ) -> *mut p13_derived_to_base_data_member_AddsValue {
        (derived_ptr!(__p, p13_derived_to_base_data_member_AddsValue, __base)
            as *mut p13_derived_to_base_data_member_AddsValue)
    }
}
pub unsafe fn test_0() {
    let mut pm: DataMemberPointer = (DataMemberPointer::from_offset(::std::mem::offset_of!(
        p13_derived_to_base_data_member_AddsValue,
        value
    ) as isize))
    .convert(
        -((::std::mem::offset_of!(p13_derived_to_base_data_member_AddsValue, __base)) as isize),
    );
    let mut obj: p13_derived_to_base_data_member_AddsValue =
        <p13_derived_to_base_data_member_AddsValue>::default();
    obj.__base.own = 1;
    obj.value = 2;
    let base: *mut p13_derived_to_base_data_member_LacksValue = &mut obj.__base;
    assert!(((*(base).wrapping_byte_offset((pm).offset()).cast::<i32>()) == (2)));
    (*(base).wrapping_byte_offset((pm).offset()).cast::<i32>()) = 3;
    assert!(((obj.value) == (3)));
    assert!(((obj.__base.own) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_derived_to_base_member_function_LacksIncrement {
    pub own: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_derived_to_base_member_function_AddsIncrement {
    pub __base: p13_derived_to_base_member_function_LacksIncrement,
    pub value: i32,
}
impl Upcast<p13_derived_to_base_member_function_LacksIncrement>
    for p13_derived_to_base_member_function_AddsIncrement
{
    unsafe fn upcast(
        __p: *mut p13_derived_to_base_member_function_AddsIncrement,
    ) -> *mut p13_derived_to_base_member_function_LacksIncrement {
        (base_ptr!(__p, __base) as *mut p13_derived_to_base_member_function_LacksIncrement)
    }
}
impl Downcast<p13_derived_to_base_member_function_AddsIncrement>
    for p13_derived_to_base_member_function_LacksIncrement
{
    unsafe fn downcast(
        __p: *mut p13_derived_to_base_member_function_LacksIncrement,
    ) -> *mut p13_derived_to_base_member_function_AddsIncrement {
        (derived_ptr!(
            __p,
            p13_derived_to_base_member_function_AddsIncrement,
            __base
        ) as *mut p13_derived_to_base_member_function_AddsIncrement)
    }
}
impl p13_derived_to_base_member_function_AddsIncrement {
    pub unsafe fn increment(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p13_derived_to_base_member_function_AddsIncrement);
        (*this).value.prefix_inc();
    }
}
pub unsafe fn test_1() {
    let mut pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p13_derived_to_base_member_function_LacksIncrement>)>,
    > = (MemberFunctionPointer::new(Some(
        p13_derived_to_base_member_function_AddsIncrement::increment
            as unsafe fn(LvalueRef<p13_derived_to_base_member_function_AddsIncrement>),
    )))
    .convert::<unsafe fn(LvalueRef<p13_derived_to_base_member_function_LacksIncrement>)>(
        -((::std::mem::offset_of!(p13_derived_to_base_member_function_AddsIncrement, __base))
            as isize),
    );
    let mut obj: p13_derived_to_base_member_function_AddsIncrement =
        <p13_derived_to_base_member_function_AddsIncrement>::default();
    obj.__base.own = 1;
    obj.value = 2;
    let base: *mut p13_derived_to_base_member_function_LacksIncrement = &mut obj.__base;
    pmf.call(LvalueRef::bind(base));
    assert!(((obj.value) == (3)));
    assert!(((obj.__base.own) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_null_converts_to_null_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_null_converts_to_null_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_null_converts_to_null_InheritsValue {
    pub __base: p13_null_converts_to_null_Precedes,
    pub __base_1: p13_null_converts_to_null_DeclaresValue,
}
impl Upcast<p13_null_converts_to_null_Precedes> for p13_null_converts_to_null_InheritsValue {
    unsafe fn upcast(
        __p: *mut p13_null_converts_to_null_InheritsValue,
    ) -> *mut p13_null_converts_to_null_Precedes {
        (base_ptr!(__p, __base) as *mut p13_null_converts_to_null_Precedes)
    }
}
impl Downcast<p13_null_converts_to_null_InheritsValue> for p13_null_converts_to_null_Precedes {
    unsafe fn downcast(
        __p: *mut p13_null_converts_to_null_Precedes,
    ) -> *mut p13_null_converts_to_null_InheritsValue {
        (derived_ptr!(__p, p13_null_converts_to_null_InheritsValue, __base)
            as *mut p13_null_converts_to_null_InheritsValue)
    }
}
impl Upcast<p13_null_converts_to_null_DeclaresValue> for p13_null_converts_to_null_InheritsValue {
    unsafe fn upcast(
        __p: *mut p13_null_converts_to_null_InheritsValue,
    ) -> *mut p13_null_converts_to_null_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p13_null_converts_to_null_DeclaresValue)
    }
}
impl Downcast<p13_null_converts_to_null_InheritsValue> for p13_null_converts_to_null_DeclaresValue {
    unsafe fn downcast(
        __p: *mut p13_null_converts_to_null_DeclaresValue,
    ) -> *mut p13_null_converts_to_null_InheritsValue {
        (derived_ptr!(__p, p13_null_converts_to_null_InheritsValue, __base_1)
            as *mut p13_null_converts_to_null_InheritsValue)
    }
}
pub unsafe fn test_2() {
    let mut derived_pm: DataMemberPointer = DataMemberPointer::null();
    let mut base_pm: DataMemberPointer = (derived_pm).convert(
        -((::std::mem::offset_of!(p13_null_converts_to_null_InheritsValue, __base_1)) as isize),
    );
    assert!(((base_pm).is_null()));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_round_trip_yields_original_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_round_trip_yields_original_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p13_round_trip_yields_original_InheritsValue {
    pub __base: p13_round_trip_yields_original_Precedes,
    pub __base_1: p13_round_trip_yields_original_DeclaresValue,
}
impl Upcast<p13_round_trip_yields_original_Precedes>
    for p13_round_trip_yields_original_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p13_round_trip_yields_original_InheritsValue,
    ) -> *mut p13_round_trip_yields_original_Precedes {
        (base_ptr!(__p, __base) as *mut p13_round_trip_yields_original_Precedes)
    }
}
impl Downcast<p13_round_trip_yields_original_InheritsValue>
    for p13_round_trip_yields_original_Precedes
{
    unsafe fn downcast(
        __p: *mut p13_round_trip_yields_original_Precedes,
    ) -> *mut p13_round_trip_yields_original_InheritsValue {
        (derived_ptr!(__p, p13_round_trip_yields_original_InheritsValue, __base)
            as *mut p13_round_trip_yields_original_InheritsValue)
    }
}
impl Upcast<p13_round_trip_yields_original_DeclaresValue>
    for p13_round_trip_yields_original_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p13_round_trip_yields_original_InheritsValue,
    ) -> *mut p13_round_trip_yields_original_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p13_round_trip_yields_original_DeclaresValue)
    }
}
impl Downcast<p13_round_trip_yields_original_InheritsValue>
    for p13_round_trip_yields_original_DeclaresValue
{
    unsafe fn downcast(
        __p: *mut p13_round_trip_yields_original_DeclaresValue,
    ) -> *mut p13_round_trip_yields_original_InheritsValue {
        (derived_ptr!(__p, p13_round_trip_yields_original_InheritsValue, __base_1)
            as *mut p13_round_trip_yields_original_InheritsValue)
    }
}
pub unsafe fn test_3() {
    let mut derived_pm: DataMemberPointer = (DataMemberPointer::from_offset(
        ::std::mem::offset_of!(p13_round_trip_yields_original_DeclaresValue, value) as isize,
    ))
    .convert(
        ((::std::mem::offset_of!(p13_round_trip_yields_original_InheritsValue, __base_1)) as isize),
    );
    let mut base_pm: DataMemberPointer = (derived_pm).convert(
        -((::std::mem::offset_of!(p13_round_trip_yields_original_InheritsValue, __base_1))
            as isize),
    );
    assert!(
        ((base_pm)
            == (DataMemberPointer::from_offset(::std::mem::offset_of!(
                p13_round_trip_yields_original_DeclaresValue,
                value
            ) as isize)))
    );
    let mut obj: p13_round_trip_yields_original_DeclaresValue =
        p13_round_trip_yields_original_DeclaresValue { value: 2 };
    assert!(
        ((*(&mut obj as *mut p13_round_trip_yields_original_DeclaresValue)
            .wrapping_byte_offset((base_pm).offset())
            .cast::<i32>())
            == (2))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
