extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn test_1() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let mut y: i32 = 2;
    let alias: Ptr<i32> = x.as_pointer();
    alias.write(y);
    assert!({ (*x.borrow()) == 2 });
    assert!({ (alias).clone() } == { x.as_pointer() });
    y = 9;
    assert!((alias.read()) == 2);
}
pub fn test_2() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let y: Value<i32> = Rc::new(RefCell::new(2));
    let pointer: Value<Ptr<i32>> = Rc::new(RefCell::new(x.as_pointer()));
    let alias: Ptr<Ptr<i32>> = pointer.as_pointer();
    alias.write(y.as_pointer());
    assert!({ ({ (*pointer.borrow()).clone() } == { y.as_pointer() }) });
    (alias.read()).write(7);
    assert!({ (*y.borrow()) == 7 });
    assert!({ (*x.borrow()) == 1 });
}
pub fn assign_through_3(target: LvalueRef<i32>, mut value: i32) {
    let target = target.as_pointer();
    target.write(value);
}
pub fn as_lvalue_reference_4(target: LvalueRef<i32>) -> LvalueRef<i32> {
    let target = target.as_pointer();
    return LvalueRef::bind((target).clone());
}
pub fn test_5() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    {
        assign_through_3(LvalueRef::bind(x.as_pointer()), 5)
    };
    assert!({ (*x.borrow()) == 5 });
    let lvalue_of_lvalue: Ptr<i32> = x.as_pointer();
    let rvalue_of_lvalue: Ptr<i32> = x.as_pointer();
    let lvalue_of_rvalue: Ptr<i32> = x.as_pointer();
    lvalue_of_lvalue.write(6);
    assert!({ (*x.borrow()) == 6 });
    rvalue_of_lvalue.write(7);
    assert!({ (*x.borrow()) == 7 });
    lvalue_of_rvalue.write(8);
    assert!({ (*x.borrow()) == 8 });
    assert!({ (lvalue_of_lvalue).clone() } == { x.as_pointer() });
    assert!({ (rvalue_of_lvalue).clone() } == { x.as_pointer() });
    assert!({ (lvalue_of_rvalue).clone() } == { x.as_pointer() });
    ({ as_lvalue_reference_4(LvalueRef::bind(x.as_pointer())) })
        .as_pointer()
        .write(9);
    assert!({ (*x.borrow()) == 9 });
}
pub fn take_6(value: RvalueRef<i32>) -> i32 {
    let value = value.as_pointer();
    return value.read();
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(4));
    assert!(({ take_6(RvalueRef::bind(x.as_pointer()),) }) == 4);
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(11)));
                take_6(RvalueRef::bind(__tmp_0.as_pointer()))
            }) == 11
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
    };
    {
        test_2()
    };
    {
        test_5()
    };
    {
        test_7()
    };
    return 0;
}
thread_local!(
    pub static disable_sized_range_8: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = disable_sized_range_8.with(|_| ());
}
