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
pub struct p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
    pub first_calls: i32,
    pub second_calls: i32,
    pub third_calls: i32,
}
impl p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
    pub unsafe fn first(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions);
        (*this).first_calls.prefix_inc();
    }
    pub unsafe fn second(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions);
        (*this).second_calls.prefix_inc();
    }
    pub unsafe fn third(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions);
        (*this).third_calls.prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
    fn default() -> Self {
        unsafe {
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
                first_calls: 0,
                second_calls: 0,
                third_calls: 0,
            }
        }
    }
}
pub unsafe fn test_0() {
    let mut functions: [MemberFunctionPointer<
        Option<
            unsafe fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>),
        >,
    >; 3] = [
        MemberFunctionPointer::new(Some(
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions::third
                as unsafe fn(
                    LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>,
                ),
        )),
        MemberFunctionPointer::new(Some(
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions::first
                as unsafe fn(
                    LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>,
                ),
        )),
        MemberFunctionPointer::new(Some(
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions::second
                as unsafe fn(
                    LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>,
                ),
        )),
    ];
    let mut obj: p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions =
        <p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>::default();
    functions[(0) as usize].call(LvalueRef::bind(&mut obj));
    assert!(((obj.first_calls) == (0)));
    assert!(((obj.second_calls) == (0)));
    assert!(((obj.third_calls) == (1)));
    let mut element: *mut MemberFunctionPointer<
        Option<
            unsafe fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>),
        >,
    > = functions.as_mut_ptr();
    element.prefix_inc();
    assert!(
        ((element)
            == (&mut functions[(1) as usize]
                as *mut MemberFunctionPointer<
                    Option<
                        unsafe fn(
                            LvalueRef<
                                p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions,
                            >,
                        ),
                    >,
                >))
    );
    (*element).call(LvalueRef::bind(&mut obj));
    assert!(((obj.first_calls) == (1)));
    assert!(((obj.second_calls) == (0)));
    assert!(((obj.third_calls) == (1)));
    (*element.offset((1) as isize)).call(LvalueRef::bind(&mut obj));
    assert!(((obj.first_calls) == (1)));
    assert!(((obj.second_calls) == (1)));
    assert!(((obj.third_calls) == (1)));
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
