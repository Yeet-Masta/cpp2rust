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
    printf!(
        b"[%ls] [%8ls] [%-8ls] [%.3ls] [%lc] [%5lc]\n",
        Ptr::<i32>::from_string_literal(&[
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]),
        Ptr::<i32>::from_string_literal(&[104 as i32, 105 as i32, 0 as i32,]),
        Ptr::<i32>::from_string_literal(&[104 as i32, 105 as i32, 0 as i32,]),
        Ptr::<i32>::from_string_literal(&[
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]),
        120 as i32,
        121 as i32
    );
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..20).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { b.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%ls")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([(Ptr::<i32>::from_string_literal(&[
                    119 as i32, 105 as i32, 100 as i32, 101 as i32, 0 as i32,
                ]))
                .into()]),
            )
        });
        if (::std::mem::size_of::<[i8; 20]>()) > 0 {
            let __n = ::std::cmp::min(__b.len(), (::std::mem::size_of::<[i8; 20]>()) - 1);
            (__tmp_0).write_c_bytes(&__b[..__n]);
            elem!(__tmp_0, __n).write(0);
        }
        __b.len() as i32
    };
    {
        let mut __bytes = (b.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
