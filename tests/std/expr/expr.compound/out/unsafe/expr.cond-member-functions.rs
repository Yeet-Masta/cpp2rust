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
pub struct p7_4_base_and_derived_pointer_to_member_Precedes {
    pub preceding: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p7_4_base_and_derived_pointer_to_member_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p7_4_base_and_derived_pointer_to_member_InheritsValue {
    pub __base: p7_4_base_and_derived_pointer_to_member_Precedes,
    pub __base_1: p7_4_base_and_derived_pointer_to_member_DeclaresValue,
    pub own: i32,
}
impl Upcast<p7_4_base_and_derived_pointer_to_member_Precedes>
    for p7_4_base_and_derived_pointer_to_member_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p7_4_base_and_derived_pointer_to_member_InheritsValue,
    ) -> *mut p7_4_base_and_derived_pointer_to_member_Precedes {
        (base_ptr!(__p, __base) as *mut p7_4_base_and_derived_pointer_to_member_Precedes)
    }
}
impl Downcast<p7_4_base_and_derived_pointer_to_member_InheritsValue>
    for p7_4_base_and_derived_pointer_to_member_Precedes
{
    unsafe fn downcast(
        __p: *mut p7_4_base_and_derived_pointer_to_member_Precedes,
    ) -> *mut p7_4_base_and_derived_pointer_to_member_InheritsValue {
        (derived_ptr!(
            __p,
            p7_4_base_and_derived_pointer_to_member_InheritsValue,
            __base
        ) as *mut p7_4_base_and_derived_pointer_to_member_InheritsValue)
    }
}
impl Upcast<p7_4_base_and_derived_pointer_to_member_DeclaresValue>
    for p7_4_base_and_derived_pointer_to_member_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p7_4_base_and_derived_pointer_to_member_InheritsValue,
    ) -> *mut p7_4_base_and_derived_pointer_to_member_DeclaresValue {
        (base_ptr!(__p, __base_1) as *mut p7_4_base_and_derived_pointer_to_member_DeclaresValue)
    }
}
impl Downcast<p7_4_base_and_derived_pointer_to_member_InheritsValue>
    for p7_4_base_and_derived_pointer_to_member_DeclaresValue
{
    unsafe fn downcast(
        __p: *mut p7_4_base_and_derived_pointer_to_member_DeclaresValue,
    ) -> *mut p7_4_base_and_derived_pointer_to_member_InheritsValue {
        (derived_ptr!(
            __p,
            p7_4_base_and_derived_pointer_to_member_InheritsValue,
            __base_1
        ) as *mut p7_4_base_and_derived_pointer_to_member_InheritsValue)
    }
}
pub unsafe fn test_0() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p7_4_base_and_derived_pointer_to_member_DeclaresValue,
        value
    ) as isize);
    let mut derived_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p7_4_base_and_derived_pointer_to_member_InheritsValue,
        own
    ) as isize);
    let mut obj: p7_4_base_and_derived_pointer_to_member_InheritsValue =
        <p7_4_base_and_derived_pointer_to_member_InheritsValue>::default();
    obj.__base.preceding = 1;
    obj.__base_1.value = 2;
    obj.own = 3;
    let mut choose_base: bool = true;
    assert!(
        ((*(&mut obj as *mut p7_4_base_and_derived_pointer_to_member_InheritsValue)
            .wrapping_byte_offset(
                (if choose_base {
                    (base_pm).convert(
                        ((::std::mem::offset_of!(
                            p7_4_base_and_derived_pointer_to_member_InheritsValue,
                            __base_1
                        )) as isize),
                    )
                } else {
                    derived_pm
                })
                .offset()
            )
            .cast::<i32>())
            == (2))
    );
    choose_base = false;
    assert!(
        ((*(&mut obj as *mut p7_4_base_and_derived_pointer_to_member_InheritsValue)
            .wrapping_byte_offset(
                (if choose_base {
                    (base_pm).convert(
                        ((::std::mem::offset_of!(
                            p7_4_base_and_derived_pointer_to_member_InheritsValue,
                            __base_1
                        )) as isize),
                    )
                } else {
                    derived_pm
                })
                .offset()
            )
            .cast::<i32>())
            == (3))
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
