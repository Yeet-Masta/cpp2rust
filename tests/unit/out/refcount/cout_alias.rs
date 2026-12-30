extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut cond: bool = true;
    let mut os1: Ptr<Stream> = if cond {
        (libcc2rs::cout())
    } else {
        (libcc2rs::cerr())
    };
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"hello\n")).to_c_u8_bytes();
        os1.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    let os2: Ptr<Stream> = if cond {
        (libcc2rs::cout())
    } else {
        (libcc2rs::cerr())
    };
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"hello\n")).to_c_u8_bytes();
        os2.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    let is: Ptr<Stream> = libcc2rs::cin();
    assert!((is.with_mut(|__v: &mut Stream| __v.get()) == -1_i32));
    let mut is_ptr: Ptr<Stream> = (libcc2rs::cin());
    assert!((is_ptr.with_mut(|__v: &mut Stream| __v.get()) == -1_i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
