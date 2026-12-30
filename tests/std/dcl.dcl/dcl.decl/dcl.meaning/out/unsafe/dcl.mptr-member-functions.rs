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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p2_pointer_to_member_function_HasTwoMemberFunctions {
    pub first_total: i32,
    pub second_total: i32,
}
impl p2_pointer_to_member_function_HasTwoMemberFunctions {
    pub unsafe fn first(this: LvalueRef<Self>, mut amount: i32) {
        let this = (this.as_ptr() as *mut p2_pointer_to_member_function_HasTwoMemberFunctions);
        (*this).first_total += amount;
    }
    pub unsafe fn second(this: LvalueRef<Self>, mut amount: i32) {
        let this = (this.as_ptr() as *mut p2_pointer_to_member_function_HasTwoMemberFunctions);
        (*this).second_total += amount;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p2_pointer_to_member_function_HasTwoMemberFunctions {
    fn default() -> Self {
        unsafe {
            p2_pointer_to_member_function_HasTwoMemberFunctions {
                first_total: 0,
                second_total: 0,
            }
        }
    }
}
pub unsafe fn test_0() {
    let mut pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_HasTwoMemberFunctions>, i32)>,
    > = MemberFunctionPointer::new(Some(
        p2_pointer_to_member_function_HasTwoMemberFunctions::first
            as unsafe fn(LvalueRef<p2_pointer_to_member_function_HasTwoMemberFunctions>, i32),
    ));
    let mut obj: p2_pointer_to_member_function_HasTwoMemberFunctions =
        <p2_pointer_to_member_function_HasTwoMemberFunctions>::default();
    pmf.call(LvalueRef::bind(&mut obj), 3);
    assert!(((obj.first_total) == (3)));
    assert!(((obj.second_total) == (0)));
    pmf = MemberFunctionPointer::new(Some(
        p2_pointer_to_member_function_HasTwoMemberFunctions::second
            as unsafe fn(LvalueRef<p2_pointer_to_member_function_HasTwoMemberFunctions>, i32),
    ));
    pmf.call(LvalueRef::bind(&mut obj), 4);
    assert!(((obj.first_total) == (3)));
    assert!(((obj.second_total) == (4)));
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
