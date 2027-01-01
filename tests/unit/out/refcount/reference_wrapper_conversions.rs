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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct H {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<H> = Rc::new(RefCell::new(H { a: 1, b: 2 }));
    let mut r: Ptr<H> = (h.as_pointer()).bind_lvalue().as_pointer();
    let x: Ptr<H> = (r).clone();
    field!(x, a).write(5);
    assert!({ (*h.borrow()).a } == 5);
    field!(r, b).write(9);
    assert!({ (*h.borrow()).b } == 9);
    let mut m: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(H, a) as isize);
    assert!(((r).member::<i32>(m).read()) == 5);
    assert!({ (*(r).upgrade().deref()).b } == 9);
    0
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
