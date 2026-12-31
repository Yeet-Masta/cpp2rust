extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct packed {
    #[offset(0)]
    pub a: u16,
    #[offset(2)]
    pub b: i8,
    #[offset(3)]
    #[bits(24, 2)]
    pub f: u8,
}
pub fn step_0(mut x: u16) -> u16 {
    return (((((x as u32).wrapping_mul((5_u32 as u32))).wrapping_add(1_u32)) as u16) & 0xFFF);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: u16 = (((4095) as u16) & 0xFFF);
    {
        match ({}, &mut (a)) {
            (_, __tmp_0) => {
                (*__tmp_0) = (((*__tmp_0).wrapping_add(1)) & 0xFFF);
            }
        }
    };
    printf!(b"%u ", (a as u32));
    {
        match ({}, &mut (a)) {
            (_, __tmp_1) => {
                (*__tmp_1) = (((*__tmp_1).wrapping_sub(1)) & 0xFFF);
            }
        }
    };
    printf!(b"%u ", (a as u32));
    {
        match ({ 10 }, &mut (a)) {
            (__tmp_2, __tmp_3) => {
                (*__tmp_3) = (((((*__tmp_3) as i32) + __tmp_2) as u16) & 0xFFF);
            }
        }
    };
    printf!(b"%u ", (a as u32));
    a = (((a).wrapping_neg()) & 0xFFF);
    printf!(b"%u ", (a as u32));
    a = ((!a) & 0xFFF);
    printf!(b"%u ", (a as u32));
    {
        match ({ 3 }, &mut (a)) {
            (__tmp_4, __tmp_5) => {
                (*__tmp_5) = (((*__tmp_5) << (__tmp_4 as u16)) & 0xFFF);
            }
        }
    };
    printf!(b"%u ", (a as u32));
    a = (((((a).wrapping_mul(a)) & 0xFFF).wrapping_sub(((((1) as u16) & 0xFFF) as u16))) & 0xFFF);
    printf!(b"%u\n", (a as u32));
    let mut b: i8 = ((((100) as i8) << 1) >> 1);
    printf!(b"%d ", (b as i32));
    b = ((((-65_i32) as i8) << 1) >> 1);
    printf!(b"%d ", (b as i32));
    {
        match ({ 2 }, &mut (b)) {
            (__tmp_6, __tmp_7) => {
                (*__tmp_7) = ((((*__tmp_7) >> (__tmp_6 as i8)) << 1) >> 1);
            }
        }
    };
    printf!(b"%d\n", (b as i32));
    let mut big: u128 = (((1) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
    {
        match ({ 99 }, &mut (big)) {
            (__tmp_8, __tmp_9) => {
                (*__tmp_9) = (((*__tmp_9) << (__tmp_8 as u128)) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
            }
        }
    };
    {
        match (
            {
                (((big).wrapping_sub((((1) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF)))
                    & 0xFFFFFFFFFFFFFFFFFFFFFFFFF)
            },
            &mut (big),
        ) {
            (__tmp_10, __tmp_11) => {
                (*__tmp_11) = (((*__tmp_11).wrapping_add(__tmp_10)) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
            }
        }
    };
    printf!(b"%llx %llx\n", ((big >> 64) as u64), (big as u64));
    {
        match (
            { (((1) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF) },
            &mut (big),
        ) {
            (__tmp_12, __tmp_13) => {
                (*__tmp_13) = (((*__tmp_13).wrapping_add(__tmp_12)) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF);
            }
        }
    };
    printf!(
        b"%d\n",
        ((big == (((0) as u128) & 0xFFFFFFFFFFFFFFFFFFFFFFFFF)) as i32)
    );
    let mut s: packed = packed {
        a: (((4000) as u16) & 0xFFF),
        b: ((((-3_i32) as i8) << 1) >> 1),
        f: (((3) as u8) & 0x7),
    };
    {
        match ({ 200 }, &mut (s.a)) {
            (__tmp_14, __tmp_15) => {
                (*__tmp_15) = (((((*__tmp_15) as i32) + __tmp_14) as u16) & 0xFFF);
            }
        }
    };
    {
        match ({ 1 }, &mut (s.b)) {
            (__tmp_16, __tmp_17) => {
                (*__tmp_17) = ((((((*__tmp_17) as i32) - __tmp_16) as i8) << 1) >> 1);
            }
        }
    };
    printf!(b"%u %d %u\n", (s.a as u32), (s.b as i32), (s.f as u32));
    let list: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (((1) as u16) & 0xFFF),
        (((2) as u16) & 0xFFF),
        (((4095) as u16) & 0xFFF),
    ])));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                let __rhs = ({ step_0({ ((*list.borrow())[(i) as usize]).clone() }) });
                (*list.borrow_mut())[(i) as usize] = __rhs;
            }
            i.prefix_inc();
        }
    }
    let mut p: Ptr<u16> = (list.decay().offset(2));
    {
        match ({ 1 }, &(p)) {
            (__tmp_18, __tmp_19) => __tmp_19.with_mut(|__tmp_19| {
                (*__tmp_19) = (((((*__tmp_19) as i32) - __tmp_18) as u16) & 0xFFF);
            }),
        }
    };
    printf!(
        b"%u %u %u\n",
        ((*list.borrow())[(0) as usize] as u32),
        ((*list.borrow())[(1) as usize] as u32),
        ((p.read()) as u32)
    );
    let mut lit: i8 = 5_i8;
    let mut ulit: u8 = 13_u8;
    printf!(
        b"%zu %zu %d %d\n",
        ::std::mem::size_of::<u16>(),
        ::std::mem::size_of::<i128>(),
        ((lit + ((((1_i8) as i8) << 4) >> 4)) as i32),
        ((((ulit).wrapping_mul((((2_u8) as u8) & 0xF))) & 0xF) as i32)
    );
    printf!(
        b"%d %d\n",
        (((a as i32) > 5) as i32),
        ((((((5) as u16) & 0xFFF) as i32) == 5) as i32)
    );
    switch!(match (*list.borrow())[(0) as usize] {
        __v if __v == (((6) as u16) & 0xFFF) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"six")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
            break;
        }
        _ => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"other")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
        }
    });
    let mut d: f64 = (a as f64);
    let mut from: u16 = (99.5_f64 as u16);
    printf!(b"%g %u %d\n", d, (from as u32), ((8388608 >= 128) as i32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
