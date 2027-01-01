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
#[byte_size(8)]
pub struct p1_pointer_to_member_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl p1_pointer_to_member_HasTwoInts {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn test_0() {
    let mut null_pm: DataMemberPointer = DataMemberPointer::null();
    let mut first_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p1_pointer_to_member_HasTwoInts,
        first
    ) as isize);
    let mut second_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p1_pointer_to_member_HasTwoInts,
        second
    ) as isize);
    let mut null_pmf: MemberFunctionPointer<FnPtr<fn(LvalueRef<p1_pointer_to_member_HasTwoInts>)>> =
        MemberFunctionPointer::null();
    let mut run_pmf: MemberFunctionPointer<FnPtr<fn(LvalueRef<p1_pointer_to_member_HasTwoInts>)>> =
        MemberFunctionPointer::new(
            FnPtr::<fn(LvalueRef<p1_pointer_to_member_HasTwoInts>)>::new(
                p1_pointer_to_member_HasTwoInts::run,
            ),
        );
    let mut null_as_bool: bool = !(null_pm).is_null();
    assert!(!(null_as_bool));
    let mut first_as_bool: bool = !(first_pm).is_null();
    assert!(first_as_bool);
    let mut second_as_bool: bool = !(second_pm).is_null();
    assert!(second_as_bool);
    let mut null_function_as_bool: bool = !(null_pmf).is_null();
    assert!(!(null_function_as_bool));
    let mut run_as_bool: bool = !(run_pmf).is_null();
    assert!(run_as_bool);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_0()
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
