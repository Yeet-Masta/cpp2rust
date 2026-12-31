extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static size_0: Value<i32> = Rc::new(RefCell::new(4));
);
pub type color = u8;
pub const color_red: color = 0;
pub const color_green: color = 200;
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
const _: () = assert!(
    (::std::mem::size_of::<color>() == 1_usize),
    "sizeof(enum color) == 1"
);
pub fn unnamed_1(mut _a0: i32, mut b: i32) -> i32 {
    return b;
}
pub fn quit_2() {
    libcc2rs::cpp2rust_exit((0));
}
pub fn variadic_3(__args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    return 3;
}
pub fn total_4(mut n: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut s: i32 = 0;
    'loop_: while (n.postfix_dec() != 0) {
        s += (*ap.borrow_mut()).arg::<i32>();
    }
    return s;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __literal0: Value<i32> = Rc::new(RefCell::new(0_i32));
    let i: Value<i32> = Rc::new(RefCell::new(1000000));
    let mut j: i32 = 10;
    let mut k: i32 = 3;
    k += j;
    let mut arr: [i32; 4] = [0_i32; 4];
    let mut t: bool = true;
    let mut p: Ptr<i32> = Ptr::<i32>::null();
    let np: Value<AnyPtr> = Rc::new(RefCell::new(Ptr::<()>::null().to_any()));
    printf!(
        b"%d %d %d %d %d %d %d\n",
        (*i.borrow()),
        j,
        k,
        arr[(3) as usize],
        (t as i32),
        (((p).is_null()) as i32),
        ((true) as i32)
    );
    let mut wide: i64 = ((((1) as i64) << 27) >> 27);
    {
        match ({ 35 }, &mut (wide)) {
            (__tmp_0, __tmp_1) => {
                (*__tmp_1) = ((((*__tmp_1) << (__tmp_0 as i64)) << 27) >> 27);
            }
        }
    };
    let mut small: u8 = (((31) as u8) & 0x1F);
    {
        match ({}, &mut (small)) {
            (_, __tmp_2) => {
                (*__tmp_2) = (((*__tmp_2).wrapping_add(1)) & 0x1F);
            }
        }
    };
    printf!(b"%lld %d\n", (wide as i64), (small as i32));
    let r: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b"%d",
        (::libcc2rs::mul_overflow((65536), (65536), (r.as_pointer())) as i32)
    );
    printf!(b" %d\n", (*r.borrow()));
    printf!(
        b"%u %u %u %d\n",
        (1_u32.leading_zeros() as u32),
        (7_u32.count_ones() as u32),
        (9_u32.checked_next_power_of_two().unwrap_or(0)),
        ((8_u32.is_power_of_two()) as i32)
    );
    let mut pt: point = point { x: 0_i32, y: 2 };
    printf!(
        b"%d %d %d\n",
        pt.x,
        (color_green as i32),
        ({ unnamed_1(1, 2,) })
    );
    printf!(
        b"%d %d\n",
        ({
            variadic_3(Box::new([
                (1).into(),
                (Ptr::<i8>::from_string_literal(b"a")).into(),
            ]))
        }),
        ({ total_4(3, Box::new([(1).into(), (2).into(), (3).into(),])) })
    );
    let mut u: Ptr<u8> = Ptr::<u8>::from_string_literal(&[195 as u8, 169 as u8, 0 as u8]);
    printf!(b"%d\n", ((elem!(u, 0).read()) as i32));
    let mut d: Ptr<i8> = libcc2rs::c_strdup((Ptr::<i8>::from_string_literal(b"dup")));
    let mut e: Ptr<i8> = libcc2rs::c_strndup((Ptr::<i8>::from_string_literal(b"dupe")), (2_usize));
    printf!(b"%s %s\n", (d).clone(), (e).clone());
    libcc2rs::c_free(((d).to_any()));
    libcc2rs::c_free(((e).to_any()));
    switch!(match (*i.borrow()) {
        __v if __v == 1 => {}
        _ => {}
    });
    let mut q: Ptr<i32> = ({
        (*__literal0.borrow_mut()) = 5;
        (__literal0.as_pointer())
    });
    q.with_mut(|__v| {
        __v.prefix_inc();
    });
    printf!(b"%d\n", (q.read()));
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"c23")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    printf!(b"%b %#B\n", 5_u32, 5_u32);
    ({ quit_2() });
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = size_0.with(|_| ());
}
