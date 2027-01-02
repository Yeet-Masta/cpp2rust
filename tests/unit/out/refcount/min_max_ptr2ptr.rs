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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(10));
    let b: Value<i32> = Rc::new(RefCell::new(20));
    let pa: Value<Ptr<i32>> = Rc::new(RefCell::new(a.as_pointer()));
    let pb: Value<Ptr<i32>> = Rc::new(RefCell::new(b.as_pointer()));
    let mut ppa: Ptr<Ptr<i32>> = pa.as_pointer();
    let mut ppb: Ptr<Ptr<i32>> = pb.as_pointer();
    let mut r1: i32 = libcc2rs::max((ppa.read()).read(), (ppb.read()).read());
    let mut r2: i32 = libcc2rs::min((ppa.read()).read(), (ppb.read()).read());
    assert!((r1 + r2) == 30);
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([2, 1])));
    let mut low: Ptr<i32> = values.decay().offset(0);
    let mut high: Ptr<i32> = values.decay().offset(1);
    assert!({ libcc2rs::min((low).clone(), (high).clone()) } == { (low).clone() });
    assert!({ libcc2rs::min((high).clone(), (low).clone()) } == { (low).clone() });
    assert!({ libcc2rs::max((low).clone(), (high).clone()) } == { (high).clone() });
    assert!({ libcc2rs::max((high).clone(), (low).clone()) } == { (high).clone() });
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
