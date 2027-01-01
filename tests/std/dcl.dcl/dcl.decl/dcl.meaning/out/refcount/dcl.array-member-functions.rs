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
#[byte_size(12)]
pub struct p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
    #[offset(0)]
    pub first_calls: i32,
    #[offset(4)]
    pub second_calls: i32,
    #[offset(8)]
    pub third_calls: i32,
}
impl p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
    pub fn first(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, first_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn second(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, second_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn third(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, third_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
    fn default() -> Self {
        {
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions {
                first_calls: 0,
                second_calls: 0,
                third_calls: 0,
            }
        }
    }
}
pub fn test_0() {
    let functions: Value<
        Box<
            [MemberFunctionPointer<
                FnPtr<
                    fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>),
                >,
            >],
        >,
    > = Rc::new(RefCell::new(Box::<[_]>::from([
        MemberFunctionPointer::new(FnPtr::<
            fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>),
        >::new(
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions::third,
        )),
        MemberFunctionPointer::new(FnPtr::<
            fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>),
        >::new(
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions::first,
        )),
        MemberFunctionPointer::new(FnPtr::<
            fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>),
        >::new(
            p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions::second,
        )),
    ])));
    let obj: Value<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions> = Rc::new(
        RefCell::new(<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>::default()),
    );
    {
        ({ ((*functions.borrow())[(0) as usize]).clone() }).call(LvalueRef::bind(obj.as_pointer()))
    };
    assert!({ (*obj.borrow()).first_calls } == 0);
    assert!({ (*obj.borrow()).second_calls } == 0);
    assert!({ (*obj.borrow()).third_calls } == 1);
    let mut element: Ptr<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p6_array_of_pointers_to_member_functions_HasThreeMemberFunctions>)>,
        >,
    > = functions.decay();
    element.prefix_inc();
    assert!({ (element).clone() } == { functions.decay().offset(1) });
    {
        (element.read()).call(LvalueRef::bind(obj.as_pointer()))
    };
    assert!({ (*obj.borrow()).first_calls } == 1);
    assert!({ (*obj.borrow()).second_calls } == 0);
    assert!({ (*obj.borrow()).third_calls } == 1);
    {
        (elem!(element, 1).read()).call(LvalueRef::bind(obj.as_pointer()))
    };
    assert!({ (*obj.borrow()).first_calls } == 1);
    assert!({ (*obj.borrow()).second_calls } == 1);
    assert!({ (*obj.borrow()).third_calls } == 1);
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
