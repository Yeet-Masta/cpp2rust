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
#[byte_size(12)]
pub struct Triple {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: bool,
    #[offset(8)]
    pub c: i32,
}
pub fn sum_0(t: LvalueRef<Const<Triple>>) -> i32 {
    let t = t.const_cast();
    let __decomp_1: Ptr<Triple> = (t).clone();
    return ((field!(__decomp_1, a).read() + (if field!(__decomp_1, b).read() { 1 } else { 0 }))
        + field!(__decomp_1, c).read());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let t: Value<Triple> = Rc::new(RefCell::new(Triple {
        a: 10,
        b: false,
        c: 20,
    }));
    let __decomp_2: Ptr<Triple> = t.as_pointer();
    field!(__decomp_2, a).write(11);
    field!(__decomp_2, b).write(true);
    {
        field!(__decomp_2, c).with_mut(|__v| *__v = *__v + 1)
    };
    assert!(({ (*t.borrow()).a } == 11));
    assert!(({ (*t.borrow()).b }));
    assert!(({ (*t.borrow()).c } == 21));
    (*t.borrow_mut()).a = 12;
    assert!((field!(__decomp_2, a).read() == 12));
    let __decomp_3: Ptr<Triple> = t.as_pointer();
    (*t.borrow_mut()).c = 30;
    assert!((field!(__decomp_3, a).read() == 12));
    assert!((field!(__decomp_3, b).read()));
    assert!((field!(__decomp_3, c).read() == 30));
    assert!((({ sum_0(LvalueRef::bind(t.as_pointer()),) }) == 43));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
