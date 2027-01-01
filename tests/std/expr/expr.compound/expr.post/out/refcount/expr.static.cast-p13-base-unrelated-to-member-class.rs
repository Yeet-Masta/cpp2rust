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
#[byte_size(4)]
pub struct DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Unrelated {
    #[offset(0)]
    pub other: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct InheritsBoth {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: DeclaresValue,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: Unrelated,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut derived_pm: DataMemberPointer =
        (DataMemberPointer::from_offset(offset_of_field!(DeclaresValue, value) as isize))
            .convert(((offset_of_field!(InheritsBoth, __base)) as isize));
    let mut unrelated_pm: DataMemberPointer =
        (derived_pm).convert(-((offset_of_field!(InheritsBoth, __base_1)) as isize));
    let obj: Value<Unrelated> = Rc::new(RefCell::new(Unrelated { other: 1 }));
    return ((obj.as_pointer()).member::<i32>(unrelated_pm).read());
}
pub fn __cpp2rust_init_globals() {}
