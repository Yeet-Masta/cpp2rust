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
#[byte_size(8)]
pub struct p2_pointer_to_member_function_HasTwoMemberFunctions {
    #[offset(0)]
    pub first_total: i32,
    #[offset(4)]
    pub second_total: i32,
}
impl p2_pointer_to_member_function_HasTwoMemberFunctions {
    pub fn first(this: LvalueRef<Self>, mut amount: i32) {
        let this = this.as_pointer();
        {
            field!(this, first_total).with_mut(|__v| *__v = *__v + amount)
        };
    }
    pub fn second(this: LvalueRef<Self>, mut amount: i32) {
        let this = this.as_pointer();
        {
            field!(this, second_total).with_mut(|__v| *__v = *__v + amount)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p2_pointer_to_member_function_HasTwoMemberFunctions {
    fn default() -> Self {
        {
            p2_pointer_to_member_function_HasTwoMemberFunctions {
                first_total: 0,
                second_total: 0,
            }
        }
    }
}
pub fn test_0() {
    let mut pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p2_pointer_to_member_function_HasTwoMemberFunctions>, i32)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_member_function_HasTwoMemberFunctions>, i32),
    >::new(
        p2_pointer_to_member_function_HasTwoMemberFunctions::first
    ));
    let obj: Value<p2_pointer_to_member_function_HasTwoMemberFunctions> = Rc::new(RefCell::new(
        <p2_pointer_to_member_function_HasTwoMemberFunctions>::default(),
    ));
    {
        pmf.call(LvalueRef::bind(obj.as_pointer()), 3)
    };
    assert!({ (*obj.borrow()).first_total } == 3);
    assert!({ (*obj.borrow()).second_total } == 0);
    pmf = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_member_function_HasTwoMemberFunctions>, i32),
    >::new(
        p2_pointer_to_member_function_HasTwoMemberFunctions::second,
    ));
    {
        pmf.call(LvalueRef::bind(obj.as_pointer()), 4)
    };
    assert!({ (*obj.borrow()).first_total } == 3);
    assert!({ (*obj.borrow()).second_total } == 4);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_0()
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
