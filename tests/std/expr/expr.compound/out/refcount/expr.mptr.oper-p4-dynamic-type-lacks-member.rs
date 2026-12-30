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
pub struct LacksValue {
    #[offset(0)]
    pub own: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct AddsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: LacksValue,
    #[offset(4)]
    pub value: i32,
}
impl Upcast<LacksValue> for AddsValue {
    fn upcast(__p: Ptr<AddsValue>) -> Ptr<LacksValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<AddsValue> for LacksValue {
    fn downcast(__p: Ptr<LacksValue>) -> Ptr<AddsValue> {
        (__p).map_non_null(|__p| __p.derived_ptr::<AddsValue>(offset_of_field!(AddsValue, __base)))
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut pm: DataMemberPointer =
        (DataMemberPointer::from_offset(offset_of_field!(AddsValue, value) as isize))
            .convert(-((offset_of_field!(AddsValue, __base)) as isize));
    let obj: Value<LacksValue> = Rc::new(RefCell::new(LacksValue { own: 1 }));
    return ((obj.as_pointer()).member::<i32>(pm).read());
}
pub fn __cpp2rust_init_globals() {}
