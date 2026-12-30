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
#[byte_size(1)]
pub struct CommonBase {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct FirstDerived {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CommonBase,
    #[offset(0)]
    pub value: i32,
}
impl Upcast<CommonBase> for FirstDerived {
    fn upcast(__p: Ptr<FirstDerived>) -> Ptr<CommonBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<FirstDerived> for CommonBase {
    fn downcast(__p: Ptr<CommonBase>) -> Ptr<FirstDerived> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<FirstDerived>(offset_of_field!(FirstDerived, __base))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct SecondDerived {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CommonBase,
    #[offset(0)]
    pub value: i32,
}
impl Upcast<CommonBase> for SecondDerived {
    fn upcast(__p: Ptr<SecondDerived>) -> Ptr<CommonBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<SecondDerived> for CommonBase {
    fn downcast(__p: Ptr<CommonBase>) -> Ptr<SecondDerived> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<SecondDerived>(offset_of_field!(SecondDerived, __base))
        })
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut first_pm: DataMemberPointer =
        (DataMemberPointer::from_offset(offset_of_field!(FirstDerived, value) as isize))
            .convert(-((offset_of_field!(FirstDerived, __base)) as isize));
    let mut second_pm: DataMemberPointer =
        (DataMemberPointer::from_offset(offset_of_field!(SecondDerived, value) as isize))
            .convert(-((offset_of_field!(SecondDerived, __base)) as isize));
    return ((first_pm == second_pm) as i32);
}
pub fn __cpp2rust_init_globals() {}
