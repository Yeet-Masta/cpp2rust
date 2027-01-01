extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(88)]
pub struct a8_t_union {
    #[offset(0)]
    #[byte_size(88)]
    #[array_len(88)]
    __bytes: Box<[u8]>,
}
impl a8_t_union {
    pub fn v(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
    pub fn a(this: Ptr<Self>) -> Ptr<i64> {
        this.reinterpret_cast()
    }
}
pub fn one_0() {
    {
        ((a8_t_union::v(dst_1.with(|v| v.as_pointer()))
            .offset((8) as isize)
            .offset((1) as isize))
        .to_any())
        .memset((0) as u8, 3_usize);
        (a8_t_union::v(dst_1.with(|v| v.as_pointer()))
            .offset((8) as isize)
            .offset((1) as isize))
        .to_any()
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 16 {
            'for_body: {
                printf!(
                    b"%x ",
                    (elem!(a8_t_union::v(dst_1.with(|v| v.as_pointer())), i).read()) as i32
                );
            }
            i.postfix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
thread_local!(
    static dst_1: Value<a8_t_union> = Rc::new(RefCell::new({
        let __u: Value<a8_t_union> =
            Rc::new(RefCell::new(<a8_t_union as ZeroInitialization>::zero_init()));
        a8_t_union::v(__u.as_pointer()).write_array([
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
            170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8, 170_u8,
        ]);
        Rc::try_unwrap(__u).ok().unwrap().into_inner()
    }));
);
pub fn foo_2(mut p1: i32, mut p2: i16) -> i32 {
    return p1 / (p2 as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        one_0()
    };
    printf!(b"%d\n", {
        foo_2(7, {
            0;
            35536_i32
        } as i16)
    });
    printf!(
        b"%d %d\n",
        (62004_i32 as i8) as i32,
        (-70000_i32 as i16) as i32
    );
    let mut s: u16 = 4464_u16;
    printf!(b"%d\n", s as i32);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
