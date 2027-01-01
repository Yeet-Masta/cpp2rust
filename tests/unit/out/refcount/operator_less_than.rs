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
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pair {
    pub fn operator_lt(this: LvalueRef<Self>, other: LvalueRef<Const<Pair>>) -> bool {
        let this = this.as_pointer();
        let other = other.const_cast();
        return ({ field!(this, x).read() } < { field!(other, x).read() })
            || (({ field!(this, x).read() } == { field!(other, x).read() })
                && ({ field!(this, y).read() } < { field!(other, y).read() }));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let pair1: Value<Pair> = Rc::new(RefCell::new(Pair { x: 1, y: 2 }));
    let pair2: Value<Pair> = Rc::new(RefCell::new(Pair { x: 1, y: 3 }));
    assert!(
        ({
            Pair::operator_lt(
                LvalueRef::bind(pair1.as_pointer()),
                LvalueRef::bind(pair2.as_pointer()),
            )
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
