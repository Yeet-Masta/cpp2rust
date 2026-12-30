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
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    let u: Value<u32> = Rc::new(RefCell::new(0_u32));
    let l: Value<i64> = Rc::new(RefCell::new(0_i64));
    let ul: Value<u64> = Rc::new(RefCell::new(0_u64));
    let c: Value<u8> = Rc::new(RefCell::new(0_u8));
    let s: Value<i16> = Rc::new(RefCell::new(0_i16));
    let ll: Value<i64> = Rc::new(RefCell::new(0_i64));
    printf!(
        b"%d ",
        (::libcc2rs::add_overflow(2147483647, 1, (r.as_pointer())) as i32)
    );
    printf!(b"%d ", (*r.borrow()));
    printf!(
        b"%d ",
        (::libcc2rs::sub_overflow(1_u32, 2_u32, (u.as_pointer())) as i32)
    );
    printf!(b"%u ", (*u.borrow()));
    printf!(
        b"%d ",
        (::libcc2rs::sub_overflow(1_u32, 2_u32, (r.as_pointer())) as i32)
    );
    printf!(b"%d ", (*r.borrow()));
    (*r.borrow_mut()) = 5;
    if !(::libcc2rs::mul_overflow({ (*r.borrow()) }, { (*r.borrow()) }, (r.as_pointer()))) {
        printf!(b"%d ", (*r.borrow()));
    }
    let mut p: Ptr<i32> = (r.as_pointer());
    if ::libcc2rs::mul_overflow((p.read()), 2147483647, (p).clone()) {
        printf!(b"[%d] ", (p.read()));
    }
    let mut n: usize = ((18446744073709551615_u64) as usize);
    let z: Value<usize> = Rc::new(RefCell::new(0_usize));
    printf!(
        b"%d %zu ",
        (::libcc2rs::add_overflow(n, 1, (z.as_pointer())) as i32),
        (*z.borrow())
    );
    printf!(
        b"%d ",
        (::libcc2rs::add_overflow(200, 55, (c.as_pointer())) as i32)
    );
    printf!(b"%d ", ((*c.borrow()) as i32));
    printf!(
        b"%d ",
        (::libcc2rs::add_overflow((-2147483647_i32 - 1), -1_i32, (r.as_pointer())) as i32)
    );
    printf!(b"%d ", (*r.borrow()));
    printf!(
        b"%d ",
        (::libcc2rs::mul_overflow(
            (((9223372036854775807_u64).wrapping_mul((2_u64 as u64)) as u64)
                .wrapping_add((1_u64 as u64))),
            2_u64,
            (ul.as_pointer())
        ) as i32)
    );
    printf!(b"%lu ", (*ul.borrow()));
    printf!(
        b"%d ",
        (::libcc2rs::sub_overflow((-9223372036854775807_i64 - 1_i64), 1_i64, (ll.as_pointer()))
            as i32)
    );
    printf!(b"%lld ", (*ll.borrow()));
    let mut a: i64 = (-3_i32 as i64);
    let mut b: u8 = 7_u8;
    printf!(
        b"%d %d\n",
        (::libcc2rs::mul_overflow(a, b, (s.as_pointer())) as i32),
        ((*s.borrow()) as i32)
    );
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2])));
    ::libcc2rs::add_overflow(
        { (*arr.borrow())[(0) as usize] },
        { (*arr.borrow())[(1) as usize] },
        (arr.decay().offset(0)),
    );
    printf!(
        b"%d %d\n",
        { (*arr.borrow())[(0) as usize] },
        if ((::libcc2rs::mul_overflow(4_i64, 5_i64, (l.as_pointer())) as i32) != 0) {
            -1_i32
        } else {
            ((*l.borrow()) as i32)
        }
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
