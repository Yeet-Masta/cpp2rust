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
    let s: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"usr/lib/x.so\0")));
    libcc2rs::c_strchr((s.decay()), ('/' as i32)).write(((':' as i32) as i8));
    libcc2rs::c_strrchr((s.decay()), ('/' as i32)).write(((';' as i32) as i8));
    printf!(
        b"%s %s\n",
        s.decay(),
        libcc2rs::c_gnu_basename((Ptr::<i8>::from_string_literal(b"usr/lib/y.so")))
    );
    printf!(
        b"%s %d\n",
        libcc2rs::c_gnu_basename((Ptr::<i8>::from_string_literal(b"plain"))),
        (((libcc2rs::c_strchr((s.decay()), ('q' as i32))).is_null()) as i32)
    );
    {
        let mut __byte = ((s.decay()).to_any()).reinterpret_cast::<u8>();
        while __byte.read() != ('x' as i32) as u8 {
            __byte = __byte.offset(1);
        }
        __byte.to_any()
    }
    .reinterpret_cast::<i8>()
    .write((('X' as i32) as i8));
    {
        let mut __bytes = (s.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
