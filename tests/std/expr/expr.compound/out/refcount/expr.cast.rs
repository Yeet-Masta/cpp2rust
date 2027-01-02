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
pub fn set_1(r: LvalueRef<i32>) {
    let r = r.as_pointer();
    r.write(7);
}
pub fn take_2(r: RvalueRef<i32>) {
    let r = r.as_pointer();
    r.write(8);
}
pub fn test_3() {
    let v: Value<i32> = Rc::new(RefCell::new(1));
    let cr: Ptr<i32> = v.as_pointer();
    {
        set_1(LvalueRef::bind((cr).clone()))
    };
    assert!({ (*v.borrow()) == 7 });
    {
        take_2(RvalueRef::bind((cr).clone()))
    };
    assert!({ (*v.borrow()) == 8 });
    object!(vec_, CxxVector<i32>, |vec_| CxxVector::construct(
        vec_.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let cvec: Ptr<CxxVector<i32>> = vec_.as_pointer();
    CxxVector::push_back(((cvec).clone()).bind_lvalue(), 2);
    assert!({ (*vec_.borrow()).size() == 2_usize });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_3()
    };
    return 0;
}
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
}
