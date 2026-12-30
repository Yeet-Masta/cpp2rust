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
pub struct CommonBase {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct FirstDerived {
    pub __base: CommonBase,
    pub value: i32,
}
impl Upcast<CommonBase> for FirstDerived {
    unsafe fn upcast(__p: *mut FirstDerived) -> *mut CommonBase {
        (base_ptr!(__p, __base) as *mut CommonBase)
    }
}
impl Downcast<FirstDerived> for CommonBase {
    unsafe fn downcast(__p: *mut CommonBase) -> *mut FirstDerived {
        (derived_ptr!(__p, FirstDerived, __base) as *mut FirstDerived)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct SecondDerived {
    pub __base: CommonBase,
    pub value: i32,
}
impl Upcast<CommonBase> for SecondDerived {
    unsafe fn upcast(__p: *mut SecondDerived) -> *mut CommonBase {
        (base_ptr!(__p, __base) as *mut CommonBase)
    }
}
impl Downcast<SecondDerived> for CommonBase {
    unsafe fn downcast(__p: *mut CommonBase) -> *mut SecondDerived {
        (derived_ptr!(__p, SecondDerived, __base) as *mut SecondDerived)
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut first_pm: DataMemberPointer =
        (DataMemberPointer::from_offset(::std::mem::offset_of!(FirstDerived, value) as isize))
            .convert(-((::std::mem::offset_of!(FirstDerived, __base)) as isize));
    let mut second_pm: DataMemberPointer =
        (DataMemberPointer::from_offset(::std::mem::offset_of!(SecondDerived, value) as isize))
            .convert(-((::std::mem::offset_of!(SecondDerived, __base)) as isize));
    return (((first_pm) == (second_pm)) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
