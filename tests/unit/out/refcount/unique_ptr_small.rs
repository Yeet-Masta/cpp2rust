extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn change_0(n: LvalueRef<UniquePtr<i32>>) {
    let n = n.as_pointer();
    let m: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(20)));
    let _dtor_m = DestroyGuard::new(&m);
    {
        let __p = (*m.borrow_mut()).release();
        UniquePtr::reset(((n).clone()).bind_lvalue(), __p);
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::<i32>::make(10)));
    let _dtor_n = DestroyGuard::new(&n);
    ({ change_0(LvalueRef::bind(n.as_pointer())) });
    assert!(((({ (*n.borrow()).get() }).read()) == 20));
    let empty: Value<UniquePtr<i32>> = Rc::new(RefCell::new(UniquePtr::default()));
    let _dtor_empty = DestroyGuard::new(&empty);
    assert!(({ (*empty.borrow()).is_null() }));
    assert!(({ !(*n.borrow()).is_null() }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
