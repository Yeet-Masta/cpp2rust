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
pub struct p1_pointer_to_member_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
impl p1_pointer_to_member_HasTwoInts {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p1_pointer_to_member_HasTwoInts);
    }
}
pub unsafe fn test_0() {
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_pointer_to_member_HasTwoInts,
        first
    ) as isize);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_pointer_to_member_HasTwoInts,
        second
    ) as isize);
    let mut null_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_pointer_to_member_HasTwoInts>)>,
    > = MemberFunctionPointer::null();
    let mut run_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_pointer_to_member_HasTwoInts>)>,
    > = MemberFunctionPointer::new(Some(
        p1_pointer_to_member_HasTwoInts::run
            as unsafe fn(LvalueRef<p1_pointer_to_member_HasTwoInts>),
    ));
    let mut null_as_bool: bool = !(null_pm).is_null();
    assert!((!(null_as_bool)));
    let mut first_as_bool: bool = !(first_pm).is_null();
    assert!((first_as_bool));
    let mut second_as_bool: bool = !(second_pm).is_null();
    assert!((second_as_bool));
    let mut null_function_as_bool: bool = !(null_pmf).is_null();
    assert!((!(null_function_as_bool)));
    let mut run_as_bool: bool = !(run_pmf).is_null();
    assert!((run_as_bool));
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
