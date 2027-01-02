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
    let plain: Ptr<i32> = x.as_pointer();
    let read_only: Ptr<i32> = x.as_pointer();
    plain.write(2);
    assert!((read_only.read()) == 2);
    assert!({ (read_only).clone() } == { x.as_pointer() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p5_3_reference_to_rvalue_Counter {
    #[offset(0)]
    pub count: i32,
}
pub fn make_2(mut count: i32) -> p5_3_reference_to_rvalue_Counter {
    return p5_3_reference_to_rvalue_Counter { count: count };
}
pub fn test_3() {
    temporary!(__tmp_0: Value<p5_3_reference_to_rvalue_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let kept: Ptr<p5_3_reference_to_rvalue_Counter> =
        temporary!(__tmp_0 = Rc::new(RefCell::new({ make_2(3,) })));
    temporary!(__tmp_1: Value<p5_3_reference_to_rvalue_Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let owned: Ptr<p5_3_reference_to_rvalue_Counter> =
        temporary!(__tmp_1 = Rc::new(RefCell::new({ make_2(4,) })));
    {
        field!(owned, count).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(field!(kept, count).read() == 3);
    assert!(field!(owned, count).read() == 5);
    temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let number: Ptr<i32> = temporary!(__tmp_2 = Rc::new(RefCell::new(7)));
    temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let temporary: Ptr<i32> = temporary!(__tmp_3 = Rc::new(RefCell::new(8)));
    {
        temporary.with_mut(|__v| *__v = *__v + 1)
    };
    assert!((number.read()) == 7);
    assert!((temporary.read()) == 9);
}
pub fn which_4(_a0: LvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 1;
}
pub fn which_5(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = _a0.const_cast();
    return 2;
}
pub fn which_6(_a0: RvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 3;
}
pub fn test_7() {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    let y: Value<i32> = Rc::new(RefCell::new(0));
    assert!(({ which_4(LvalueRef::bind(x.as_pointer()),) }) == 1);
    assert!(({ which_5(LvalueRef::bind(y.as_pointer()),) }) == 2);
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(5)));
                which_6(RvalueRef::bind(__tmp_4.as_pointer()))
            }) == 3
        )
    };
    assert!(({ which_6(RvalueRef::bind(x.as_pointer()),) }) == 3);
}
pub fn which_8(_a0: LvalueRef<Const<i32>>) -> i32 {
    let _a0 = _a0.const_cast();
    return 1;
}
pub fn which_9(_a0: RvalueRef<i32>) -> i32 {
    let _a0 = _a0.as_pointer();
    return 2;
}
pub fn test_10() {
    let x: Value<i32> = Rc::new(RefCell::new(0));
    assert!(({ which_8(LvalueRef::bind(x.as_pointer()),) }) == 1);
    assert!(({ which_9(RvalueRef::bind(x.as_pointer()),) }) == 2);
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
                which_9(RvalueRef::bind(__tmp_5.as_pointer()))
            }) == 2
        )
    };
}
pub fn test_11() {
    let x: Value<i32> = Rc::new(RefCell::new(1));
    let moved: Ptr<i32> = x.as_pointer();
    moved.write(6);
    assert!({ (*x.borrow()) == 6 });
    assert!({ (moved).clone() } == { x.as_pointer() });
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
        test_3()
    };
    {
        test_7()
    };
    {
        test_10()
    };
    {
        test_11()
    };
    return 0;
}
thread_local!(
    pub static disable_sized_range_12: Value<bool> = Rc::new(RefCell::new(false));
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
    let _ = disable_sized_range_12.with(|_| ());
}
