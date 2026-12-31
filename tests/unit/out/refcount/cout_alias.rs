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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
