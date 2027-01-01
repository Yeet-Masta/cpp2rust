extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn escape_0(value: LvalueRef<i32>) {
    let value = value.as_pointer();
    ::libcc2rs::atomic_fence();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let sum: Value<i32> = Rc::new(RefCell::new(0));
    {
        ::libcc2rs::safe_asm!(".p2align 5", options(att_syntax));
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                (*sum.borrow_mut()) += i;
                {
                    escape_0(LvalueRef::bind(sum.as_pointer()))
                };
                if (*sum.borrow()) > 2 {
                    ::libcc2rs::atomic_fence();
                }
            }
            i.prefix_inc();
        }
    }
    printf!(b"%d\n", *sum.borrow());
    return 0;
}
pub fn __cpp2rust_init_globals() {}
