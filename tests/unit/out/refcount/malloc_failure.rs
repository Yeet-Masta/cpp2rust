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
    let mut big: usize = (1 as usize) << (60 + argc);
    let mut p: Ptr<i8> = libcc2rs::c_malloc(3_usize).reinterpret_cast::<i8>();
    elem!(p, 1).write(7_i8);
    libcc2rs::cpp2rust_errno().write(0);
    printf!(
        b"%d %d\n",
        ((libcc2rs::c_malloc(big)).is_null()) as i32,
        ((libcc2rs::cpp2rust_errno().read()) == libc::ENOMEM) as i32
    );
    printf!(
        b"%d\n",
        ((libcc2rs::c_realloc((p).to_any(), big)).is_null()) as i32
    );
    printf!(
        b"%d\n",
        ((libcc2rs::c_calloc(big, 32_usize)).is_null()) as i32
    );
    printf!(
        b"%d\n",
        ((libcc2rs::c_aligned_alloc(64_usize, big)).is_null()) as i32
    );
    printf!(b"%d\n", (elem!(p, 1).read()) as i32);
    libcc2rs::c_free((p).to_any());
    p = libcc2rs::c_malloc(0_usize).reinterpret_cast::<i8>();
    printf!(b"%d\n", (!((p).is_null())) as i32);
    libcc2rs::c_free((p).to_any());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
