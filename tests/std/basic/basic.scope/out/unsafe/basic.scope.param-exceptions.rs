#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut body_runs_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut handler_runs_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn recover_2(mut fallback: i32) -> i32 {
    match ::libcc2rs::catch::<()>(&["i"], || unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut body_runs_0)).prefix_inc();
        ::libcc2rs::throw_unsafe(
            (Box::leak(Box::new(8)) as *mut i32),
            "int",
            [("i", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut thrown: i32 = (*__thrown);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_1)).prefix_inc();
                return ((fallback) + (thrown));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn test_3() {
    assert!(((recover_2(30,)) == (38)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut body_runs_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut handler_runs_1)) == (1)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_3();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const body_runs_0);
    std::cell::LazyCell::force(&*&raw const handler_runs_1);
}
