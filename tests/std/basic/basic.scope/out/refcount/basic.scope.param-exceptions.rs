extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static body_runs_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static handler_runs_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn recover_2(mut fallback: i32) -> i32 {
    match ::libcc2rs::catch::<()>(&["i"], || {
        (*body_runs_0.with(Value::clone).borrow_mut()).prefix_inc();
        ::libcc2rs::throw(Ptr::alloc(8), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut thrown: i32 = __thrown.read();
                (*handler_runs_1.with(Value::clone).borrow_mut()).prefix_inc();
                return fallback + thrown;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn test_3() {
    assert!(({ recover_2(30,) }) == 38);
    assert!(body_runs_0.with(|rc| *rc.borrow()) == 1);
    assert!(handler_runs_1.with(|rc| *rc.borrow()) == 1);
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
pub fn __cpp2rust_init_globals() {
    let _ = body_runs_0.with(|_| ());
    let _ = handler_runs_1.with(|_| ());
}
