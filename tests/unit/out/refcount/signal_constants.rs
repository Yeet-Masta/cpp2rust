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
    let mut a: FnPtr<fn(i32)> = (<FnPtr<fn(i32)>>::from_int((1) as usize));
    let mut b: FnPtr<fn(i32)> = (FnPtr::<fn(i32)>::null());
    let mut c: FnPtr<fn(i32)> = (<FnPtr<fn(i32)>>::from_int((-1_i32) as usize));
    printf!(
        b"%d %d %d %d\n",
        ((a == (<FnPtr<fn(i32)>>::from_int((1) as usize))) as i32),
        (((b).is_null()) as i32),
        ((c == (<FnPtr<fn(i32)>>::from_int((-1_i32) as usize))) as i32),
        (({ (a).clone() } == { (c).clone() }) as i32)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
