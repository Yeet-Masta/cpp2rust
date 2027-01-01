extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type foo = u32;
pub const foo_e0: foo = 0;
pub const foo_e1: foo = 1;
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    pub eval: foo,
}
thread_local!(
    pub static s_1: Value<anon_0> = <Value<anon_0>>::default();
);
pub fn next_2(mut e: foo) -> foo {
    return (if (e as u32) == ((foo_e0 as i32) as u32) {
        foo_e1 as i32
    } else {
        foo_e0 as i32
    }) as foo;
}
pub fn early_3(mut x: i32) -> i32 {
    if x != 0 {
        return 0_i32;
    }
    return 3;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __rhs = { next_2((foo_e0 as i32) as foo) };
    (*s_1.with(Value::clone).borrow_mut()).eval = __rhs;
    switch!(match { s_1.with(|rc| *rc.borrow()).eval } as u32 {
        __v if __v == ((foo_e0 as i32) as u32) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"0")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
            break;
        }
        __v if __v == ((foo_e1 as i32) as u32) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"1")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => __bytes.len() as i32,
                    false => -1,
                }
            };
        }
        _ => {}
    });
    {
        early_3(1)
    };
    printf!(b"%d\n", { early_3(0,) });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = s_1.with(|_| ());
}
