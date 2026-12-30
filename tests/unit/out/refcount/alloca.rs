extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    pub b: f64,
}
pub fn sum_0(mut n: i32) -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    let mut a: Ptr<i32> = __frame
        .alloca((n as usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)))
        .reinterpret_cast::<i32>();
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                elem!(a, i).write((i * i));
            }
            i.postfix_inc();
        }
    }
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                s += (elem!(a, i).read());
            }
            i.postfix_inc();
        }
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __frame = ::libcc2rs::Frame::default();
    printf!(b"%d\n", ({ sum_0(10,) }));
    let mut s: Ptr<i8> = __frame.alloca(20_usize).reinterpret_cast::<i8>();
    {
        let mut __s = (Ptr::<i8>::from_string_literal(b"hello")).to_c_u8_bytes();
        __s.push(0);
        (s).write_c_bytes(&__s);
        ((s).clone())
    };
    printf!(b"%s\n", (s).clone());
    let mut p: Ptr<P> = __frame
        .alloca((2_usize).wrapping_mul((16usize as usize)))
        .reinterpret_cast::<P>();
    field!(elem!(p, 1), b).write(2.5_f64);
    field!(elem!(p, 1), a).write(3);
    printf!(
        b"%d %g\n",
        elem!(p, 1).with(|__s| __s.a),
        elem!(p, 1).with(|__s| __s.b)
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 3) {
            'for_body: {
                let mut l: Ptr<i64> = __frame
                    .alloca(::std::mem::size_of::<i64>())
                    .reinterpret_cast::<i64>();
                l.write((i as i64));
                printf!(b"%ld ", (l.read()));
            }
            i.postfix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
