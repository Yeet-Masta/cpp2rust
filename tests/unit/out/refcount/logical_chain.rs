extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};

pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(c: i32, v: Ptr<Ptr<i8>>) -> i32 {
    let mut a: i32 = c;
    if (((a == 1) && (a != 0) && (!(a != 0))) || (a > 0) || (a == 7) || ((a == 9) || (a == 10))) {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
                true => 0,
                false => -1,
            }
        };
    }
    let mut r: i32 = (((a != 0) || (c > 3) || (a < 0)) as i32);
    'loop_: while ((a != 0) && (c != 0) && (r != 0)) {
        a = 0;
    }
    printf!(b"%d %d\n", r, (((a != 0) || (r != 0) || (c != 0)) as i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
