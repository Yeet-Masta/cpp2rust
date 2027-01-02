extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut cond: bool = true;
    let mut os1: Ptr<Stream> = if cond {
        libcc2rs::cout()
    } else {
        libcc2rs::cerr()
    };
    {
        os1.with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"hello\n")))
        });
    };
    let os2: Ptr<Stream> = if cond {
        libcc2rs::cout()
    } else {
        libcc2rs::cerr()
    };
    {
        os2.with_mut(|__v: &mut Stream| {
            __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"hello\n")))
        });
    };
    let is: Ptr<Stream> = libcc2rs::cin();
    assert!(is.with_mut(|__v: &mut Stream| __v.get()) == -1_i32);
    let mut is_ptr: Ptr<Stream> = libcc2rs::cin();
    assert!(is_ptr.with_mut(|__v: &mut Stream| __v.get()) == -1_i32);
    return 0;
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
