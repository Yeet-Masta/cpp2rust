extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(p: LvalueRef<UniquePtr<i32>>) {
    let p = p.as_pointer();
    let q: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(7)));
    let _dtor_q = DestroyGuard::new(&q);
    {
        let __p = (*q.borrow_mut()).release();
        UniquePtr::reset(((p).clone()).bind_lvalue(), __p);
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(5)));
    let _dtor_a = DestroyGuard::new(&a);
    ({ change_0(LvalueRef::bind(a.as_pointer())) });
    assert!(((({ (*a.borrow()).get() }).read()) == 7));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
