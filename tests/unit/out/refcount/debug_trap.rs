extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn on_trap_0(mut s: i32) {
    printf!(b"trap %d\n", (s == 5) as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    libcc2rs::set_signal_handler(5, FnPtr::<fn(i32)>::new(on_trap_0));
    libcc2rs::raise_signal(libc::SIGTRAP);
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"after")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
