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
    let mut x: f64 = 1.5_f64;
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(b"%Lf %.3Le %d\n", x, (x * 2_f64), 7);
    {
        let mut __tmp_0 = { b.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%.*Lg|%s")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([
                    (5).into(),
                    (x).into(),
                    (Ptr::<i8>::from_string_literal(b"s")).into(),
                ]),
            )
        });
        if (64_usize) > 0 {
            let __n = ::std::cmp::min(__b.len(), (64_usize) - 1);
            (__tmp_0).write_c_bytes(&__b[..__n]);
            elem!((__tmp_0), __n).write(0);
        }
        __b.len() as i32
    };
    {
        let mut __bytes = (b.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let y: Value<f64> = Rc::new(RefCell::new(0_f64));
    libcc2rs::c_sscanf(
        (Ptr::<i8>::from_string_literal(b"2.25")),
        (Ptr::<i8>::from_string_literal(b"%Lf")),
        &Box::<[VaArg]>::from([(y.as_pointer()).into()]),
    );
    printf!(b"%Lg\n", (*y.borrow()));
    fprintf!(libcc2rs::c_stdout(), b"%Lf\n", (*y.borrow()));
    0
}
pub fn __cpp2rust_init_globals() {}
