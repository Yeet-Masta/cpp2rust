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
pub struct HasMemberFunction {
    pub value: i32,
}
impl HasMemberFunction {
    pub unsafe fn read(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut HasMemberFunction);
        return (*this).value;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pmf: MemberFunctionPointer<Option<unsafe fn(LvalueRef<HasMemberFunction>) -> i32>> =
        MemberFunctionPointer::null();
    let mut obj: HasMemberFunction = HasMemberFunction { value: 3 };
    return pmf.call(LvalueRef::bind(&mut obj));
}
pub unsafe fn __cpp2rust_init_globals() {}
