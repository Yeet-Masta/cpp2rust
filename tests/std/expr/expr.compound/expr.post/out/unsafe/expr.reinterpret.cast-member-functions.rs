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
pub struct p10_1_member_function_round_trip_CountsCalls {
    pub calls: i32,
}
impl p10_1_member_function_round_trip_CountsCalls {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut p10_1_member_function_round_trip_CountsCalls;
        (*this).calls.prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p10_1_member_function_round_trip_CountsCalls {
    fn default() -> Self {
        unsafe { p10_1_member_function_round_trip_CountsCalls { calls: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p10_1_member_function_round_trip_Unrelated {
    __empty: EmptyObject,
}
pub unsafe fn test_0() {
    let mut converted: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p10_1_member_function_round_trip_Unrelated>, i32)>,
    > = (MemberFunctionPointer::new(Some(
        p10_1_member_function_round_trip_CountsCalls::run
            as unsafe fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>),
    )))
    .convert::<unsafe fn(LvalueRef<p10_1_member_function_round_trip_Unrelated>, i32)>(0);
    let mut back: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>)>,
    > = (converted)
        .convert::<unsafe fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>)>(0);
    assert!(
        (back)
            == (MemberFunctionPointer::new(Some(
                p10_1_member_function_round_trip_CountsCalls::run
                    as unsafe fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>)
            )))
    );
    let mut obj: p10_1_member_function_round_trip_CountsCalls =
        <p10_1_member_function_round_trip_CountsCalls>::default();
    back.call(LvalueRef::bind(&mut obj));
    assert!((obj.calls) == (1));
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
