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
pub union anon_0 {
    pub as_int: i32,
    pub as_unsigned: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_1_anonymous_union_member_HasAnonymousUnion {
    pub before: i32,
    pub anon_0: anon_0,
}
pub unsafe fn test_1() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p3_1_anonymous_union_member_HasAnonymousUnion,
        anon_0
    ) as isize);
    let mut obj: p3_1_anonymous_union_member_HasAnonymousUnion =
        <p3_1_anonymous_union_member_HasAnonymousUnion>::default();
    obj.before = 1;
    obj.anon_0.as_int = 2;
    assert!(
        ((*(&mut obj as *mut p3_1_anonymous_union_member_HasAnonymousUnion)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (2))
    );
    (*(&mut obj as *mut p3_1_anonymous_union_member_HasAnonymousUnion)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>()) = 3;
    assert!(((obj.anon_0.as_int) == (3)));
    assert!(((obj.before) == (1)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_1_member_named_through_derived_class_DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p3_1_member_named_through_derived_class_InheritsValue {
    pub __base: p3_1_member_named_through_derived_class_DeclaresValue,
    pub own: i32,
}
impl Upcast<p3_1_member_named_through_derived_class_DeclaresValue>
    for p3_1_member_named_through_derived_class_InheritsValue
{
    unsafe fn upcast(
        __p: *mut p3_1_member_named_through_derived_class_InheritsValue,
    ) -> *mut p3_1_member_named_through_derived_class_DeclaresValue {
        (base_ptr!(__p, __base) as *mut p3_1_member_named_through_derived_class_DeclaresValue)
    }
}
impl Downcast<p3_1_member_named_through_derived_class_InheritsValue>
    for p3_1_member_named_through_derived_class_DeclaresValue
{
    unsafe fn downcast(
        __p: *mut p3_1_member_named_through_derived_class_DeclaresValue,
    ) -> *mut p3_1_member_named_through_derived_class_InheritsValue {
        (derived_ptr!(
            __p,
            p3_1_member_named_through_derived_class_InheritsValue,
            __base
        ) as *mut p3_1_member_named_through_derived_class_InheritsValue)
    }
}
pub unsafe fn test_2() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p3_1_member_named_through_derived_class_DeclaresValue,
        value
    ) as isize);
    let mut base: p3_1_member_named_through_derived_class_DeclaresValue =
        p3_1_member_named_through_derived_class_DeclaresValue { value: 3 };
    assert!(
        ((*(&mut base as *mut p3_1_member_named_through_derived_class_DeclaresValue)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (3))
    );
    let mut derived: p3_1_member_named_through_derived_class_InheritsValue =
        p3_1_member_named_through_derived_class_InheritsValue {
            __base: p3_1_member_named_through_derived_class_DeclaresValue { value: 4 },
            own: 5,
        };
    assert!(
        ((*(&mut derived.__base as *mut p3_1_member_named_through_derived_class_DeclaresValue
            as *mut p3_1_member_named_through_derived_class_DeclaresValue)
            .wrapping_byte_offset((pm).offset())
            .cast::<i32>())
            == (4))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_2();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
