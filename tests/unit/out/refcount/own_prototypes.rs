extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn cmp_0(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return ({ (a.reinterpret_cast::<i32>().read()) } - { (b.reinterpret_cast::<i32>().read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..20).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let v: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2])));
    {
        let __compare = (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_0));
        libcc2rs::c_sort(
            ((v.decay()).to_any()),
            (3_u64 as usize),
            ((::std::mem::size_of::<i32>() as u64) as usize),
            |__a, __b| __compare.call(__a, __b),
        )
    };
    {
        let mut __tmp_0 = { b.decay() };
        let __b = (Ptr::<i8>::from_string_literal(b"%d%d%d")).with_c_bytes(|__fmt| {
            libcc2rs::format_c(
                __fmt,
                &Box::<[VaArg]>::from([
                    ((*v.borrow())[(0) as usize]).into(),
                    ((*v.borrow())[(1) as usize]).into(),
                    ((*v.borrow())[(2) as usize]).into(),
                ]),
            )
        });
        (__tmp_0).write_c_bytes(&__b);
        elem!((__tmp_0), __b.len()).write(0);
        __b.len() as i32
    };
    printf!(
        b"%s %d %c %g %d\n",
        b.decay(),
        (libcc2rs::c_strtol((b.decay()), Ptr::null(), 10) as i32 + 1),
        if (0..=255).contains(&('a' as i32)) {
            (('a' as i32) as u8).to_ascii_uppercase() as i32
        } else {
            ('a' as i32)
        },
        (2_f64).powf((10_f64)),
        ((b.decay()).to_any()).memcmp(
            &((Ptr::<i8>::from_string_literal(b"123")).to_any()),
            (3_usize as usize)
        )
    );
    libcc2rs::cpp2rust_exit(((libcc2rs::c_rand() < 0) as i32));
    0
}
pub fn __cpp2rust_init_globals() {}
