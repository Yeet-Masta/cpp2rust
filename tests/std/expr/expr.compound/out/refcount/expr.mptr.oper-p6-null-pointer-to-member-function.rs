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
pub struct HasMemberFunction {
    #[offset(0)]
    pub value: i32,
}
impl HasMemberFunction {
    pub fn read(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, value).read();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut pmf: MemberFunctionPointer<FnPtr<fn(LvalueRef<HasMemberFunction>) -> i32>> =
        MemberFunctionPointer::null();
    let obj: Value<HasMemberFunction> = Rc::new(RefCell::new(HasMemberFunction { value: 3 }));
    return ({ pmf.call(LvalueRef::bind(obj.as_pointer())) });
}
pub fn __cpp2rust_init_globals() {}
