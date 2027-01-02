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
        b"%g %g %d %zu\n",
        (2_f64).sqrt(),
        (-1.5_f64).abs(),
        (-3_i32).abs(),
        (Ptr::<i8>::from_string_literal(b"abc"))
            .to_c_string_iterator()
            .count()
    );
    let mut p: Ptr<i8> = libcc2rs::c_malloc(4_usize).reinterpret_cast::<i8>();
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"ok")).to_c_u8_bytes();
        __s.push(0);
        (p).write_c_bytes(&__s);
        (p).clone()
    };
    {
        let mut __bytes = (p).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    libcc2rs::c_free((p).to_any());
    0
}
pub fn __cpp2rust_init_globals() {}
