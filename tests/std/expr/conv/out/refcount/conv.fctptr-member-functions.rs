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
pub struct p1_pointer_to_noexcept_member_function_HasNoexceptMember {
    #[offset(0)]
    pub calls: i32,
}
impl p1_pointer_to_noexcept_member_function_HasNoexceptMember {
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
impl Default for p1_pointer_to_noexcept_member_function_HasNoexceptMember {
    fn default() -> Self {
        { p1_pointer_to_noexcept_member_function_HasNoexceptMember { calls: 0 } }
    }
}
pub fn test_0() {
    let mut noexcept_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_pointer_to_noexcept_member_function_HasNoexceptMember>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p1_pointer_to_noexcept_member_function_HasNoexceptMember>),
    >::new(
        p1_pointer_to_noexcept_member_function_HasNoexceptMember::run,
    ));
    let mut pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_pointer_to_noexcept_member_function_HasNoexceptMember>)>,
    > = (noexcept_pmf).clone();
    let obj: Value<p1_pointer_to_noexcept_member_function_HasNoexceptMember> = Rc::new(
        RefCell::new(<p1_pointer_to_noexcept_member_function_HasNoexceptMember>::default()),
    );
    {
        pmf.call(LvalueRef::bind(obj.as_pointer()))
    };
    assert!({ (*obj.borrow()).calls } == 1);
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
