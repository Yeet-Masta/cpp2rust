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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p10_1_member_function_round_trip_CountsCalls {
    #[offset(0)]
    pub calls: i32,
}
impl p10_1_member_function_round_trip_CountsCalls {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p10_1_member_function_round_trip_CountsCalls {
    fn default() -> Self {
        { p10_1_member_function_round_trip_CountsCalls { calls: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p10_1_member_function_round_trip_Unrelated {}
pub fn test_0() {
    let mut converted: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p10_1_member_function_round_trip_Unrelated>, i32)>,
    > = (MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>),
    >::new(p10_1_member_function_round_trip_CountsCalls::run)))
    .cast::<fn(LvalueRef<p10_1_member_function_round_trip_Unrelated>, i32)>();
    let mut back: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>)>,
    > = ((converted).clone()).cast::<fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>)>();
    assert!(
        (back
            == MemberFunctionPointer::new(FnPtr::<
                fn(LvalueRef<p10_1_member_function_round_trip_CountsCalls>),
            >::new(
                p10_1_member_function_round_trip_CountsCalls::run
            )))
    );
    let obj: Value<p10_1_member_function_round_trip_CountsCalls> = Rc::new(RefCell::new(
        <p10_1_member_function_round_trip_CountsCalls>::default(),
    ));
    ({ back.call(LvalueRef::bind(obj.as_pointer())) });
    assert!(({ (*obj.borrow()).calls } == 1));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
