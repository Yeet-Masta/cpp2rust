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
pub struct p4_6_data_member_of_repeated_base_RepeatedBase {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_data_member_of_repeated_base_FirstPath {
    pub __base: p4_6_data_member_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_data_member_of_repeated_base_RepeatedBase>
    for p4_6_data_member_of_repeated_base_FirstPath
{
    unsafe fn upcast(
        __p: *mut p4_6_data_member_of_repeated_base_FirstPath,
    ) -> *mut p4_6_data_member_of_repeated_base_RepeatedBase {
        (base_ptr!(__p, __base) as *mut p4_6_data_member_of_repeated_base_RepeatedBase)
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_FirstPath>
    for p4_6_data_member_of_repeated_base_RepeatedBase
{
    unsafe fn downcast(
        __p: *mut p4_6_data_member_of_repeated_base_RepeatedBase,
    ) -> *mut p4_6_data_member_of_repeated_base_FirstPath {
        (derived_ptr!(__p, p4_6_data_member_of_repeated_base_FirstPath, __base)
            as *mut p4_6_data_member_of_repeated_base_FirstPath)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_data_member_of_repeated_base_SecondPath {
    pub __base: p4_6_data_member_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_data_member_of_repeated_base_RepeatedBase>
    for p4_6_data_member_of_repeated_base_SecondPath
{
    unsafe fn upcast(
        __p: *mut p4_6_data_member_of_repeated_base_SecondPath,
    ) -> *mut p4_6_data_member_of_repeated_base_RepeatedBase {
        (base_ptr!(__p, __base) as *mut p4_6_data_member_of_repeated_base_RepeatedBase)
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_SecondPath>
    for p4_6_data_member_of_repeated_base_RepeatedBase
{
    unsafe fn downcast(
        __p: *mut p4_6_data_member_of_repeated_base_RepeatedBase,
    ) -> *mut p4_6_data_member_of_repeated_base_SecondPath {
        (derived_ptr!(__p, p4_6_data_member_of_repeated_base_SecondPath, __base)
            as *mut p4_6_data_member_of_repeated_base_SecondPath)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_data_member_of_repeated_base_JoinsPaths {
    pub __base: p4_6_data_member_of_repeated_base_FirstPath,
    pub __base_1: p4_6_data_member_of_repeated_base_SecondPath,
}
impl Upcast<p4_6_data_member_of_repeated_base_FirstPath>
    for p4_6_data_member_of_repeated_base_JoinsPaths
{
    unsafe fn upcast(
        __p: *mut p4_6_data_member_of_repeated_base_JoinsPaths,
    ) -> *mut p4_6_data_member_of_repeated_base_FirstPath {
        (base_ptr!(__p, __base) as *mut p4_6_data_member_of_repeated_base_FirstPath)
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_JoinsPaths>
    for p4_6_data_member_of_repeated_base_FirstPath
{
    unsafe fn downcast(
        __p: *mut p4_6_data_member_of_repeated_base_FirstPath,
    ) -> *mut p4_6_data_member_of_repeated_base_JoinsPaths {
        (derived_ptr!(__p, p4_6_data_member_of_repeated_base_JoinsPaths, __base)
            as *mut p4_6_data_member_of_repeated_base_JoinsPaths)
    }
}
impl Upcast<p4_6_data_member_of_repeated_base_SecondPath>
    for p4_6_data_member_of_repeated_base_JoinsPaths
{
    unsafe fn upcast(
        __p: *mut p4_6_data_member_of_repeated_base_JoinsPaths,
    ) -> *mut p4_6_data_member_of_repeated_base_SecondPath {
        (base_ptr!(__p, __base_1) as *mut p4_6_data_member_of_repeated_base_SecondPath)
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_JoinsPaths>
    for p4_6_data_member_of_repeated_base_SecondPath
{
    unsafe fn downcast(
        __p: *mut p4_6_data_member_of_repeated_base_SecondPath,
    ) -> *mut p4_6_data_member_of_repeated_base_JoinsPaths {
        (derived_ptr!(__p, p4_6_data_member_of_repeated_base_JoinsPaths, __base_1)
            as *mut p4_6_data_member_of_repeated_base_JoinsPaths)
    }
}
pub unsafe fn test_0() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p4_6_data_member_of_repeated_base_RepeatedBase,
        value
    ) as isize);
    let mut first_pm: DataMemberPointer = (base_pm).convert(
        ((::std::mem::offset_of!(p4_6_data_member_of_repeated_base_FirstPath, __base)) as isize),
    );
    let mut second_pm: DataMemberPointer = (base_pm).convert(
        ((::std::mem::offset_of!(p4_6_data_member_of_repeated_base_SecondPath, __base)) as isize),
    );
    let mut through_first: DataMemberPointer = (first_pm).convert(
        ((::std::mem::offset_of!(p4_6_data_member_of_repeated_base_JoinsPaths, __base)) as isize),
    );
    let mut through_second: DataMemberPointer = (second_pm).convert(
        ((::std::mem::offset_of!(p4_6_data_member_of_repeated_base_JoinsPaths, __base_1)) as isize),
    );
    assert!(
        (((base_pm).convert(
            ((::std::mem::offset_of!(p4_6_data_member_of_repeated_base_FirstPath, __base))
                as isize)
        )) == (first_pm))
    );
    assert!(((through_first) != (through_second)));
    assert!((!((through_first) == (through_second))));
    let mut obj: p4_6_data_member_of_repeated_base_JoinsPaths =
        <p4_6_data_member_of_repeated_base_JoinsPaths>::default();
    obj.__base.__base.value = 3;
    obj.__base_1.__base.value = 4;
    assert!(
        ((*(&mut obj as *mut p4_6_data_member_of_repeated_base_JoinsPaths)
            .wrapping_byte_offset((through_first).offset())
            .cast::<i32>())
            == (3))
    );
    assert!(
        ((*(&mut obj as *mut p4_6_data_member_of_repeated_base_JoinsPaths)
            .wrapping_byte_offset((through_second).offset())
            .cast::<i32>())
            == (4))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_member_function_of_repeated_base_RepeatedBase {
    pub value: i32,
}
impl p4_6_member_function_of_repeated_base_RepeatedBase {
    pub unsafe fn increment(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_6_member_function_of_repeated_base_RepeatedBase);
        (*this).value.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_member_function_of_repeated_base_FirstPath {
    pub __base: p4_6_member_function_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_member_function_of_repeated_base_RepeatedBase>
    for p4_6_member_function_of_repeated_base_FirstPath
{
    unsafe fn upcast(
        __p: *mut p4_6_member_function_of_repeated_base_FirstPath,
    ) -> *mut p4_6_member_function_of_repeated_base_RepeatedBase {
        (base_ptr!(__p, __base) as *mut p4_6_member_function_of_repeated_base_RepeatedBase)
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_FirstPath>
    for p4_6_member_function_of_repeated_base_RepeatedBase
{
    unsafe fn downcast(
        __p: *mut p4_6_member_function_of_repeated_base_RepeatedBase,
    ) -> *mut p4_6_member_function_of_repeated_base_FirstPath {
        (derived_ptr!(__p, p4_6_member_function_of_repeated_base_FirstPath, __base)
            as *mut p4_6_member_function_of_repeated_base_FirstPath)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_member_function_of_repeated_base_SecondPath {
    pub __base: p4_6_member_function_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_member_function_of_repeated_base_RepeatedBase>
    for p4_6_member_function_of_repeated_base_SecondPath
{
    unsafe fn upcast(
        __p: *mut p4_6_member_function_of_repeated_base_SecondPath,
    ) -> *mut p4_6_member_function_of_repeated_base_RepeatedBase {
        (base_ptr!(__p, __base) as *mut p4_6_member_function_of_repeated_base_RepeatedBase)
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_SecondPath>
    for p4_6_member_function_of_repeated_base_RepeatedBase
{
    unsafe fn downcast(
        __p: *mut p4_6_member_function_of_repeated_base_RepeatedBase,
    ) -> *mut p4_6_member_function_of_repeated_base_SecondPath {
        (derived_ptr!(
            __p,
            p4_6_member_function_of_repeated_base_SecondPath,
            __base
        ) as *mut p4_6_member_function_of_repeated_base_SecondPath)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_member_function_of_repeated_base_JoinsPaths {
    pub __base: p4_6_member_function_of_repeated_base_FirstPath,
    pub __base_1: p4_6_member_function_of_repeated_base_SecondPath,
}
impl Upcast<p4_6_member_function_of_repeated_base_FirstPath>
    for p4_6_member_function_of_repeated_base_JoinsPaths
{
    unsafe fn upcast(
        __p: *mut p4_6_member_function_of_repeated_base_JoinsPaths,
    ) -> *mut p4_6_member_function_of_repeated_base_FirstPath {
        (base_ptr!(__p, __base) as *mut p4_6_member_function_of_repeated_base_FirstPath)
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_JoinsPaths>
    for p4_6_member_function_of_repeated_base_FirstPath
{
    unsafe fn downcast(
        __p: *mut p4_6_member_function_of_repeated_base_FirstPath,
    ) -> *mut p4_6_member_function_of_repeated_base_JoinsPaths {
        (derived_ptr!(
            __p,
            p4_6_member_function_of_repeated_base_JoinsPaths,
            __base
        ) as *mut p4_6_member_function_of_repeated_base_JoinsPaths)
    }
}
impl Upcast<p4_6_member_function_of_repeated_base_SecondPath>
    for p4_6_member_function_of_repeated_base_JoinsPaths
{
    unsafe fn upcast(
        __p: *mut p4_6_member_function_of_repeated_base_JoinsPaths,
    ) -> *mut p4_6_member_function_of_repeated_base_SecondPath {
        (base_ptr!(__p, __base_1) as *mut p4_6_member_function_of_repeated_base_SecondPath)
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_JoinsPaths>
    for p4_6_member_function_of_repeated_base_SecondPath
{
    unsafe fn downcast(
        __p: *mut p4_6_member_function_of_repeated_base_SecondPath,
    ) -> *mut p4_6_member_function_of_repeated_base_JoinsPaths {
        (derived_ptr!(
            __p,
            p4_6_member_function_of_repeated_base_JoinsPaths,
            __base_1
        ) as *mut p4_6_member_function_of_repeated_base_JoinsPaths)
    }
}
pub unsafe fn test_1() {
    let mut base_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_RepeatedBase>)>,
    > = MemberFunctionPointer::new(Some(
        p4_6_member_function_of_repeated_base_RepeatedBase::increment
            as unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_RepeatedBase>),
    ));
    let mut first_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_FirstPath>)>,
    > = (base_pmf)
        .convert::<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_FirstPath>)>(
            ((::std::mem::offset_of!(p4_6_member_function_of_repeated_base_FirstPath, __base))
                as isize),
        );
    let mut second_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_SecondPath>)>,
    > = (base_pmf)
        .convert::<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_SecondPath>)>(
            ((::std::mem::offset_of!(p4_6_member_function_of_repeated_base_SecondPath, __base))
                as isize),
        );
    let mut through_first: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>)>,
    > = (first_pmf)
        .convert::<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>)>(
            ((::std::mem::offset_of!(p4_6_member_function_of_repeated_base_JoinsPaths, __base))
                as isize),
        );
    let mut through_second: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>)>,
    > = (second_pmf)
        .convert::<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>)>(
            ((::std::mem::offset_of!(p4_6_member_function_of_repeated_base_JoinsPaths, __base_1))
                as isize),
        );
    assert!(
        (((base_pmf)
            .convert::<unsafe fn(LvalueRef<p4_6_member_function_of_repeated_base_FirstPath>)>(
                ((::std::mem::offset_of!(p4_6_member_function_of_repeated_base_FirstPath, __base))
                    as isize)
            ))
            == (first_pmf))
    );
    assert!(((through_first) != (through_second)));
    assert!((!((through_first) == (through_second))));
    let mut obj: p4_6_member_function_of_repeated_base_JoinsPaths =
        <p4_6_member_function_of_repeated_base_JoinsPaths>::default();
    obj.__base.__base.value = 3;
    obj.__base_1.__base.value = 5;
    through_first.call(LvalueRef::bind(&mut obj));
    assert!(((obj.__base.__base.value) == (4)));
    assert!(((obj.__base_1.__base.value) == (5)));
    through_second.call(LvalueRef::bind(&mut obj));
    assert!(((obj.__base.__base.value) == (4)));
    assert!(((obj.__base_1.__base.value) == (6)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p4_6_member_functions_HasTwoMemberFunctions {
    __empty: u8,
}
impl p4_6_member_functions_HasTwoMemberFunctions {
    pub unsafe fn first(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_6_member_functions_HasTwoMemberFunctions);
    }
    pub unsafe fn second(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p4_6_member_functions_HasTwoMemberFunctions);
    }
}
pub unsafe fn test_2() {
    let mut first_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>)>,
    > = MemberFunctionPointer::new(Some(
        p4_6_member_functions_HasTwoMemberFunctions::first
            as unsafe fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>),
    ));
    let mut also_first_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>)>,
    > = MemberFunctionPointer::new(Some(
        p4_6_member_functions_HasTwoMemberFunctions::first
            as unsafe fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>),
    ));
    let mut second_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>)>,
    > = MemberFunctionPointer::new(Some(
        p4_6_member_functions_HasTwoMemberFunctions::second
            as unsafe fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>),
    ));
    assert!(((first_pmf) == (also_first_pmf)));
    assert!((!((first_pmf) != (also_first_pmf))));
    assert!(((first_pmf) != (second_pmf)));
    assert!((!((first_pmf) == (second_pmf))));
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
