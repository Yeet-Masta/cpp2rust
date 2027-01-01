extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn f_0(mut x: i32) -> i32 {
    if ((::std::arch::is_x86_feature_detected!("avx2")) as bool) {
        return ({ f_avx2_1(x) });
    }
    {
        return (x + 1);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn f_avx2_1(mut x: i32) -> i32 {
    return (x + 2);
}
pub fn g_2(mut x: i32) -> i32 {
    return (x * 3);
}
pub fn lab_3(mut x: i32) -> i32 {
    return (x - 1);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut r: i32 = ({ f_0(1) });
    printf!(
        b"%d %d %d\n",
        (((r == 2) || (r == 3)) as i32),
        ({ g_2(2,) }),
        ({ lab_3(3,) })
    );
    let mut p: FnPtr<fn(i32) -> i32> = FnPtr::<fn(i32) -> i32>::new(f_0);
    printf!(b"%d\n", (({ ({ p.call(1,) }) } == { r }) as i32));
    0
}
pub fn __cpp2rust_init_globals() {}
