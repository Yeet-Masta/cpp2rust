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
fn main_0(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        let mut __tmp_0 = { (b.decay()).to_any() };
        (__tmp_0).memcpy(
            &((Ptr::<i8>::from_string_literal(b"abc")).to_any()),
            4_u64 as usize,
        );
        (__tmp_0).clone()
    };
    printf!(
        b"%d %s\n",
        ((b.decay()).to_c_string_iterator().count()) as i32,
        b.decay()
    );
    if argc > 5 {
        std::process::abort();
    }
    if !(!(elem!(argv, 0).read()).is_null()) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_exit(0);
    0
}
pub fn __cpp2rust_init_globals() {}
