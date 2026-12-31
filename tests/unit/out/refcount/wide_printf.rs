extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
    libcc2rs::c_fwprintf(
        libcc2rs::c_stdout(),
        (Ptr::<i32>::from_string_literal(&[
            37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32, 32 as i32,
            37 as i32, 115 as i32, 10 as i32, 0 as i32,
        ])),
        &Box::<[VaArg]>::from([
            (5).into(),
            (Ptr::<i32>::from_string_literal(&[
                119 as i32, 105 as i32, 100 as i32, 101 as i32, 0 as i32,
            ]))
            .into(),
            (Ptr::<i8>::from_string_literal(b"narrow")).into(),
        ]),
    );
    libcc2rs::c_fputws(
        (Ptr::<i32>::from_string_literal(&[
            108 as i32, 105 as i32, 110 as i32, 101 as i32, 10 as i32, 0 as i32,
        ])),
        (libcc2rs::c_stdout()),
    );
    libcc2rs::c_fputwc((120 as i32), libcc2rs::c_stdout());
    libcc2rs::c_fputwc((10 as i32), (libcc2rs::c_stdout()));
    libcc2rs::c_fwprintf(
        (libcc2rs::c_stdout()),
        (Ptr::<i32>::from_string_literal(&[
            37 as i32, 53 as i32, 46 as i32, 49 as i32, 102 as i32, 124 as i32, 10 as i32, 0 as i32,
        ])),
        &Box::<[VaArg]>::from([(2.25_f64).into()]),
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
