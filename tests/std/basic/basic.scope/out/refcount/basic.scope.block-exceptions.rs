extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static handler_runs_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_1() {
    let mut code: i32 = 1;
    match ::libcc2rs::catch::<()>(&["i"], || {
        ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut code: i32 = __thrown.read();
                (*handler_runs_0.with(Value::clone).borrow_mut()).prefix_inc();
                assert!(code == 2);
                code = 3;
                assert!(code == 3);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    assert!(handler_runs_0.with(|rc| *rc.borrow()) == 1);
    assert!(code == 1);
}
thread_local!(
    pub static handler_runs_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn test_3() {
    let mut stage: i32 = 10;
    match ::libcc2rs::catch::<()>(&["i"], || {
        let mut stage: i32 = 20;
        ::libcc2rs::throw(Ptr::alloc(stage), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut thrown: i32 = __thrown.read();
                (*handler_runs_2.with(Value::clone).borrow_mut()).prefix_inc();
                assert!(thrown == 20);
                assert!(stage == 10);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    assert!(handler_runs_2.with(|rc| *rc.borrow()) == 1);
    assert!(stage == 10);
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
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = handler_runs_0.with(|_| ());
    let _ = handler_runs_2.with(|_| ());
}
