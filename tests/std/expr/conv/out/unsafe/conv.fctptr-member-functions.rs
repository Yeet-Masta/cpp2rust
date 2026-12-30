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
pub struct p1_pointer_to_noexcept_member_function_HasNoexceptMember {
    pub calls: i32,
}
impl p1_pointer_to_noexcept_member_function_HasNoexceptMember {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut p1_pointer_to_noexcept_member_function_HasNoexceptMember);
        (*this).calls.prefix_inc();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_pointer_to_noexcept_member_function_HasNoexceptMember {
    fn default() -> Self {
        unsafe { p1_pointer_to_noexcept_member_function_HasNoexceptMember { calls: 0 } }
    }
}
pub unsafe fn test_0() {
    let mut noexcept_pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_pointer_to_noexcept_member_function_HasNoexceptMember>)>,
    > = MemberFunctionPointer::new(Some(
        p1_pointer_to_noexcept_member_function_HasNoexceptMember::run
            as unsafe fn(LvalueRef<p1_pointer_to_noexcept_member_function_HasNoexceptMember>),
    ));
    let mut pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_pointer_to_noexcept_member_function_HasNoexceptMember>)>,
    > = noexcept_pmf;
    let mut obj: p1_pointer_to_noexcept_member_function_HasNoexceptMember =
        <p1_pointer_to_noexcept_member_function_HasNoexceptMember>::default();
    pmf.call(LvalueRef::bind(&mut obj));
    assert!(((obj.calls) == (1)));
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
