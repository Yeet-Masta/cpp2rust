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
    let mut n: i32 = 0;
    {
        let mut e: Ptr<Ptr<i8>> = (libcc2rs::c_environ().read());
        'loop_: while !(e.read()).is_null() {
            'for_body: {
                n.prefix_inc();
            }
            e.prefix_inc();
        }
    }
    printf!(b"%d\n", ((n > 0) as i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
