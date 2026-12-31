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
    {
        let __begin1: Value<Ptr<u8>> = Rc::new(RefCell::new(Ptr::<u8>::from_string_literal(&[
            97 as u8, 226 as u8, 130 as u8, 172 as u8, 0 as u8,
        ])));
        let __end1: Value<Ptr<u8>> = Rc::new(RefCell::new(
            Ptr::<u8>::from_string_literal(&[97 as u8, 226 as u8, 130 as u8, 172 as u8, 0 as u8])
                .offset((5_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u8 = ((*__begin1.borrow()).read());
            printf!(b"%x ", (c as u32));
        }
    }
    {
        let __begin1: Value<Ptr<i8>> =
            Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"abc")));
        let __end1: Value<Ptr<i8>> = Rc::new(RefCell::new(
            Ptr::<i8>::from_string_literal(b"abc").offset((4_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = ((*__begin1.borrow()).read());
            printf!(b"%d ", (c as i32));
        }
    }
    {
        let __begin1: Value<Ptr<u16>> = Rc::new(RefCell::new(Ptr::<u16>::from_string_literal(&[
            97 as u16, 98 as u16, 0 as u16,
        ])));
        let __end1: Value<Ptr<u16>> = Rc::new(RefCell::new(
            Ptr::<u16>::from_string_literal(&[97 as u16, 98 as u16, 0 as u16])
                .offset((3_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u16 = ((*__begin1.borrow()).read());
            printf!(b"%d ", (c as i32));
        }
    }
    let r: Ptr<u8> = Ptr::<u8>::from_string_literal(&[120 as u8, 121 as u8, 0 as u8]);
    printf!(
        b"%zu %x\n",
        ::std::mem::size_of::<[u8; 3]>(),
        ((elem!(r, 1).read()) as u32)
    );
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::from_string_literal(&[
            113 as i32, 0 as i32,
        ])));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(
            Ptr::<i32>::from_string_literal(&[113 as i32, 0 as i32]).offset((2_i64) as isize),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i32 = ((*__begin1.borrow()).read());
            printf!(b"%d\n", c);
        }
    }
    0
}
pub fn __cpp2rust_init_globals() {}
