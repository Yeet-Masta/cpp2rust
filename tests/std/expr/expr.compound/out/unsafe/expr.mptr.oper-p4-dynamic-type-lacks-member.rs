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
pub struct LacksValue {
    pub own: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct AddsValue {
    pub __base: LacksValue,
    pub value: i32,
}
impl Upcast<LacksValue> for AddsValue {
    unsafe fn upcast(__p: *mut AddsValue) -> *mut LacksValue {
        (base_ptr!(__p, __base) as *mut LacksValue)
    }
}
impl Downcast<AddsValue> for LacksValue {
    unsafe fn downcast(__p: *mut LacksValue) -> *mut AddsValue {
        (derived_ptr!(__p, AddsValue, __base) as *mut AddsValue)
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut pm: DataMemberPointer =
        (DataMemberPointer::from_offset(::std::mem::offset_of!(AddsValue, value) as isize))
            .convert(-((::std::mem::offset_of!(AddsValue, __base)) as isize));
    let mut obj: LacksValue = LacksValue { own: 1 };
    return (*(&mut obj as *mut LacksValue)
        .wrapping_byte_offset((pm).offset())
        .cast::<i32>());
}
pub unsafe fn __cpp2rust_init_globals() {}
