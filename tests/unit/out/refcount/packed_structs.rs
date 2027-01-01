extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(7)]
pub struct H {
    #[offset(0)]
    pub t: u8,
    #[offset(1)]
    pub len: u32,
    #[offset(5)]
    pub c: u16,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(13)]
pub struct P {
    #[offset(0)]
    pub a: i8,
    #[offset(1)]
    pub d: f64,
    #[offset(9)]
    #[byte_size(4)]
    #[array_len(2)]
    pub s: Box<[i16]>,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Al {
    #[offset(0)]
    pub c: i8,
    #[offset(16)]
    pub v: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<H> = Rc::new(RefCell::new(H {
        t: 1_u8,
        len: 16909060_u32,
        c: 5_u16,
    }));
    let b: Value<Box<[u8]>> = Rc::new(RefCell::new((0..7).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_0 = { (b.decay()).to_any() };
        (__tmp_0).memcpy(&((h.as_pointer()).to_any()), (7usize));
        ((__tmp_0).clone())
    };
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize) < ::std::mem::size_of::<[u8; 7]>()) {
            'for_body: {
                printf!(b"%02x", ((*b.borrow())[(i) as usize] as i32));
            }
            i.postfix_inc();
        }
    }
    printf!(b" %zu %zu %zu\n", 7usize, 13usize, 32usize);
    let mut p: P = P {
        a: (('x' as i32) as i8),
        d: 2.5_f64,
        s: Box::<[_]>::from([3_i16, 4_i16]),
    };
    p.d += 1_f64;
    p.s[(1) as usize].postfix_inc();
    printf!(
        b"%c %.1f %d\n",
        (p.a as i32),
        p.d,
        (p.s[(1) as usize] as i32)
    );
    let mut q: Ptr<H> = (h.as_pointer());
    field!(q, len).with_mut(|__v| __v.postfix_inc());
    let mut lp: Ptr<u32> = (field_ptr!(q, len));
    printf!(b"%u %u\n", field!(q, len).read(), (lp.read()));
    let al: Value<Al> = Rc::new(RefCell::new(Al {
        c: (('c' as i32) as i8),
        v: 7,
    }));
    printf!(
        b"%d %d\n",
        { (*al.borrow()).v },
        ((((al.as_pointer()).to_int()).wrapping_rem(16_usize)) as i32)
    );
    0
}
pub fn __cpp2rust_init_globals() {}
