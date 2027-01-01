extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static calls_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn count_1() -> i32 {
    return (*(*calls_0.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn without_2() -> i32 {
    {};
    {};
    return calls_0.with(|rc| *rc.borrow());
}
pub fn with_3() -> i32 {
    assert!((({ count_1() }) == 1));
    let mut p: Ptr<i8> = Ptr::<i8>::from_string_literal(b"x");
    assert!((!(p).is_null()));
    assert!(((!(p).is_null()) && (!(Ptr::<i8>::from_string_literal(b"message")).is_null())));
    return calls_0.with(|rc| *rc.borrow());
}
pub fn again_4(mut x: i32) -> i32 {
    if (x != 0) {
        {};
    } else {
        calls_0.with(|rc| *rc.borrow_mut() = 10);
    }
    return calls_0.with(|rc| *rc.borrow());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d %d\n",
        ({ without_2() }),
        ({ with_3() }),
        ({ again_4(1,) })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_0.with(|_| ());
}
