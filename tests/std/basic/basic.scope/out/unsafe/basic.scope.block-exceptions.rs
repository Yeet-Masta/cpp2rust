#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut handler_runs_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_1() {
    let mut code: i32 = 1;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(2)) as *mut i32),
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut code: i32 = (*__thrown);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_0)).prefix_inc();
                assert!(((code) == (2)));
                code = 3;
                assert!(((code) == (3)));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_0)) == (1)));
    assert!(((code) == (1)));
}
pub static mut handler_runs_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_3() {
    let mut stage: i32 = 10;
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        let mut stage: i32 = 20;
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(stage)) as *mut i32),
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut thrown: i32 = (*__thrown);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_2)).prefix_inc();
                assert!(((thrown) == (20)));
                assert!(((stage) == (10)));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_2)) == (1)));
    assert!(((stage) == (10)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_1();
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const handler_runs_0);
    std::cell::LazyCell::force(&*&raw const handler_runs_2);
}
