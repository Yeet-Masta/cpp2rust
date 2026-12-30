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
pub struct DeclaresValue {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Unrelated {
    pub other: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct InheritsBoth {
    pub __base: DeclaresValue,
    pub __base_1: Unrelated,
}
impl Upcast<DeclaresValue> for InheritsBoth {
    unsafe fn upcast(__p: *mut InheritsBoth) -> *mut DeclaresValue {
        (base_ptr!(__p, __base) as *mut DeclaresValue)
    }
}
impl Downcast<InheritsBoth> for DeclaresValue {
    unsafe fn downcast(__p: *mut DeclaresValue) -> *mut InheritsBoth {
        (derived_ptr!(__p, InheritsBoth, __base) as *mut InheritsBoth)
    }
}
impl Upcast<Unrelated> for InheritsBoth {
    unsafe fn upcast(__p: *mut InheritsBoth) -> *mut Unrelated {
        (base_ptr!(__p, __base_1) as *mut Unrelated)
    }
}
impl Downcast<InheritsBoth> for Unrelated {
    unsafe fn downcast(__p: *mut Unrelated) -> *mut InheritsBoth {
        (derived_ptr!(__p, InheritsBoth, __base_1) as *mut InheritsBoth)
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut derived_pm: DataMemberPointer =
        (DataMemberPointer::from_offset(::std::mem::offset_of!(DeclaresValue, value) as isize))
            .convert(((::std::mem::offset_of!(InheritsBoth, __base)) as isize));
    let mut unrelated_pm: DataMemberPointer =
        (derived_pm).convert(-((::std::mem::offset_of!(InheritsBoth, __base_1)) as isize));
    let mut obj: Unrelated = Unrelated { other: 1 };
    return (*(&mut obj as *mut Unrelated)
        .wrapping_byte_offset((unrelated_pm).offset())
        .cast::<i32>());
}
pub unsafe fn __cpp2rust_init_globals() {}
