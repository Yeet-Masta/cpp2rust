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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    pub __vptr: VPtr<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable>,
}
pub struct p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual,
        ::std::any::TypeId,
    ) -> *mut (),
    pub first_virtual:
        unsafe fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>),
}
impl p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    const __VTABLE_0: p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable =
        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable {
            __type: TypeInfo::of::<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>(
                c"N37p1_null_distinct_from_member_function23HasVirtualAndNonVirtualE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            first_virtual: |__this| unsafe {
                p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::first_virtual(
                    LvalueRef::bind(
                        (__this.as_ptr()
                            as *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual),
                    ),
                )
            },
        };
    pub unsafe fn first_virtual_virtual(
        this: LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>,
    ) {
        let __f = (*(this.as_ptr()
            as *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual))
            .__vptr
            .get()
            .first_virtual;
        __f(this)
    }
}
impl Polymorphic for p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    pub unsafe fn first_virtual(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual);
    }
    pub unsafe fn non_virtual(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *const p1_null_distinct_from_member_function_HasVirtualAndNonVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut p1_null_distinct_from_member_function_HasVirtualAndNonVirtual);
        (&raw mut (*this).__vptr).write(VPtr::new(
            &p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::__VTABLE_0,
        ));
    }
}
pub unsafe fn test_0() {
    let mut null_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>)>,
    > = MemberFunctionPointer::null();
    let mut virtual_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>)>,
    > = MemberFunctionPointer::new(Some(
        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::first_virtual_virtual
            as unsafe fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>),
    ));
    let mut non_virtual_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>)>,
    > = MemberFunctionPointer::new(Some(
        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::non_virtual
            as unsafe fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>),
    ));
    assert!(((virtual_pmf) != (null_pmf)));
    assert!(((non_virtual_pmf) != (null_pmf)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_null_values_compare_equal_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
pub unsafe fn test_1() {
    let mut from_nullptr: DataMemberPointer = DataMemberPointer::null();
    let mut from_zero: DataMemberPointer = DataMemberPointer::null();
    assert!(((from_nullptr) == (from_zero)));
    let mut function_from_nullptr: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_null_values_compare_equal_HasTwoInts>)>,
    > = MemberFunctionPointer::null();
    let mut function_from_zero: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_null_values_compare_equal_HasTwoInts>)>,
    > = MemberFunctionPointer::null();
    assert!(((function_from_nullptr) == (function_from_zero)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_base_to_derived_data_member_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_base_to_derived_data_member_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_base_to_derived_data_member_InheritsValue {
    pub __base: p2_base_to_derived_data_member_Precedes,
    pub __base_1: p2_base_to_derived_data_member_DeclaresValue,
    pub own: i32,
}
impl Upcast<p2_base_to_derived_data_member_Precedes>
    for p2_base_to_derived_data_member_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p2_base_to_derived_data_member_InheritsValue,
    ) -> *mut p2_base_to_derived_data_member_Precedes {
        (base_ptr!(__p, __base) as *mut p2_base_to_derived_data_member_Precedes)
    }
}
impl Downcast<p2_base_to_derived_data_member_InheritsValue>
    for p2_base_to_derived_data_member_Precedes
{
    unsafe fn downcast(
        __p: *mut p2_base_to_derived_data_member_Precedes,
    ) -> *mut p2_base_to_derived_data_member_InheritsValue {
        (derived_ptr!(__p, p2_base_to_derived_data_member_InheritsValue, __base)
            as *mut p2_base_to_derived_data_member_InheritsValue)
    }
}
impl Upcast<p2_base_to_derived_data_member_DeclaresValue>
    for p2_base_to_derived_data_member_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p2_base_to_derived_data_member_InheritsValue,
    ) -> *mut p2_base_to_derived_data_member_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p2_base_to_derived_data_member_DeclaresValue)
    }
}
impl Downcast<p2_base_to_derived_data_member_InheritsValue>
    for p2_base_to_derived_data_member_DeclaresValue
{
    unsafe fn downcast(
        __p: *mut p2_base_to_derived_data_member_DeclaresValue,
    ) -> *mut p2_base_to_derived_data_member_InheritsValue {
        (derived_ptr!(__p, p2_base_to_derived_data_member_InheritsValue, __base_1)
            as *mut p2_base_to_derived_data_member_InheritsValue)
    }
}
pub unsafe fn test_2() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p2_base_to_derived_data_member_DeclaresValue,
        value
    ) as isize);
    let mut derived_pm: DataMemberPointer = (base_pm).convert(
        ((::std::mem::offset_of!(p2_base_to_derived_data_member_InheritsValue, __base_1)) as isize),
    );
    let mut obj: p2_base_to_derived_data_member_InheritsValue =
        <p2_base_to_derived_data_member_InheritsValue>::default();
    obj.__base.preceding = 1;
    obj.__base_1.value = 2;
    obj.own = 3;
    assert!(
        ((*(&mut obj as *mut p2_base_to_derived_data_member_InheritsValue)
            .wrapping_byte_offset((derived_pm).offset())
            .cast::<i32>())
            == (2))
    );
    (*(&mut obj as *mut p2_base_to_derived_data_member_InheritsValue)
        .wrapping_byte_offset((derived_pm).offset())
        .cast::<i32>()) = 4;
    assert!(((obj.__base_1.value) == (4)));
    assert!(((obj.__base.preceding) == (1)));
    assert!(((obj.own) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_base_to_derived_member_function_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_base_to_derived_member_function_DeclaresIncrement {
    pub value: i32,
}
impl p2_base_to_derived_member_function_DeclaresIncrement {
    pub unsafe fn increment(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p2_base_to_derived_member_function_DeclaresIncrement);
        (*this).value.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_base_to_derived_member_function_InheritsIncrement {
    pub __base: p2_base_to_derived_member_function_Precedes,
    pub __base_1: p2_base_to_derived_member_function_DeclaresIncrement,
    pub own: i32,
}
impl Upcast<p2_base_to_derived_member_function_Precedes>
    for p2_base_to_derived_member_function_InheritsIncrement
{
    unsafe fn upcast(
        __p: *mut p2_base_to_derived_member_function_InheritsIncrement,
    ) -> *mut p2_base_to_derived_member_function_Precedes {
        (base_ptr!(__p, __base) as *mut p2_base_to_derived_member_function_Precedes)
    }
}
impl Downcast<p2_base_to_derived_member_function_InheritsIncrement>
    for p2_base_to_derived_member_function_Precedes
{
    unsafe fn downcast(
        __p: *mut p2_base_to_derived_member_function_Precedes,
    ) -> *mut p2_base_to_derived_member_function_InheritsIncrement {
        (derived_ptr!(
            __p,
            p2_base_to_derived_member_function_InheritsIncrement,
            __base
        ) as *mut p2_base_to_derived_member_function_InheritsIncrement)
    }
}
impl Upcast<p2_base_to_derived_member_function_DeclaresIncrement>
    for p2_base_to_derived_member_function_InheritsIncrement
{
    unsafe fn upcast(
        __p: *mut p2_base_to_derived_member_function_InheritsIncrement,
    ) -> *mut p2_base_to_derived_member_function_DeclaresIncrement {
        (base_ptr!(__p, __base_1) as *mut p2_base_to_derived_member_function_DeclaresIncrement)
    }
}
impl Downcast<p2_base_to_derived_member_function_InheritsIncrement>
    for p2_base_to_derived_member_function_DeclaresIncrement
{
    unsafe fn downcast(
        __p: *mut p2_base_to_derived_member_function_DeclaresIncrement,
    ) -> *mut p2_base_to_derived_member_function_InheritsIncrement {
        (derived_ptr!(
            __p,
            p2_base_to_derived_member_function_InheritsIncrement,
            __base_1
        ) as *mut p2_base_to_derived_member_function_InheritsIncrement)
    }
}
pub unsafe fn test_3() {
    let mut base_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p2_base_to_derived_member_function_DeclaresIncrement>)>,
    > = MemberFunctionPointer::new(Some(
        p2_base_to_derived_member_function_DeclaresIncrement::increment
            as unsafe fn(LvalueRef<p2_base_to_derived_member_function_DeclaresIncrement>),
    ));
    let mut derived_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p2_base_to_derived_member_function_InheritsIncrement>)>,
    > = (base_pmf)
        .convert::<unsafe fn(LvalueRef<p2_base_to_derived_member_function_InheritsIncrement>)>(
            ((::std::mem::offset_of!(
                p2_base_to_derived_member_function_InheritsIncrement,
                __base_1
            )) as isize),
        );
    let mut obj: p2_base_to_derived_member_function_InheritsIncrement =
        <p2_base_to_derived_member_function_InheritsIncrement>::default();
    obj.__base.preceding = 1;
    obj.__base_1.value = 2;
    obj.own = 3;
    derived_pmf.call(LvalueRef::bind(&mut obj));
    assert!(((obj.__base_1.value) == (3)));
    assert!(((obj.__base.preceding) == (1)));
    assert!(((obj.own) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_null_converts_to_null_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_null_converts_to_null_DeclaresValue {
    pub value: i32,
}
impl p2_null_converts_to_null_DeclaresValue {
    pub unsafe fn increment(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p2_null_converts_to_null_DeclaresValue);
        (*this).value.prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p2_null_converts_to_null_InheritsValue {
    pub __base: p2_null_converts_to_null_Precedes,
    pub __base_1: p2_null_converts_to_null_DeclaresValue,
}
impl Upcast<p2_null_converts_to_null_Precedes> for p2_null_converts_to_null_InheritsValue {
    unsafe fn upcast(
        __p: *mut p2_null_converts_to_null_InheritsValue,
    ) -> *mut p2_null_converts_to_null_Precedes {
        (base_ptr!(__p, __base) as *mut p2_null_converts_to_null_Precedes)
    }
}
impl Downcast<p2_null_converts_to_null_InheritsValue> for p2_null_converts_to_null_Precedes {
    unsafe fn downcast(
        __p: *mut p2_null_converts_to_null_Precedes,
    ) -> *mut p2_null_converts_to_null_InheritsValue {
        (derived_ptr!(__p, p2_null_converts_to_null_InheritsValue, __base)
            as *mut p2_null_converts_to_null_InheritsValue)
    }
}
impl Upcast<p2_null_converts_to_null_DeclaresValue> for p2_null_converts_to_null_InheritsValue {
    unsafe fn upcast(
        __p: *mut p2_null_converts_to_null_InheritsValue,
    ) -> *mut p2_null_converts_to_null_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p2_null_converts_to_null_DeclaresValue)
    }
}
impl Downcast<p2_null_converts_to_null_InheritsValue> for p2_null_converts_to_null_DeclaresValue {
    unsafe fn downcast(
        __p: *mut p2_null_converts_to_null_DeclaresValue,
    ) -> *mut p2_null_converts_to_null_InheritsValue {
        (derived_ptr!(__p, p2_null_converts_to_null_InheritsValue, __base_1)
            as *mut p2_null_converts_to_null_InheritsValue)
    }
}
pub unsafe fn test_4() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::null();
    let mut derived_pm: DataMemberPointer = (base_pm).convert(
        ((::std::mem::offset_of!(p2_null_converts_to_null_InheritsValue, __base_1)) as isize),
    );
    assert!(((derived_pm).is_null()));
    let mut base_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p2_null_converts_to_null_DeclaresValue>)>,
    > = MemberFunctionPointer::null();
    let mut derived_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p2_null_converts_to_null_InheritsValue>)>,
    > = (base_pmf).convert::<unsafe fn(LvalueRef<p2_null_converts_to_null_InheritsValue>)>(
        ((::std::mem::offset_of!(p2_null_converts_to_null_InheritsValue, __base_1)) as isize),
    );
    assert!(((derived_pmf).is_null()));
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
    test_4();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
