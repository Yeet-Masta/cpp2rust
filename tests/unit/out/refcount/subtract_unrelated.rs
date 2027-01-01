extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn overlap_0(mut a: Ptr<i8>, mut b: Ptr<i8>, mut n: usize) -> i32 {
    let mut d: isize = (((a).clone() - (b).clone()) as i64 as isize);
    return (((d > -(n as isize)) && (d < (n as isize))) as i32);
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(36)]
pub struct S {
    #[offset(0)]
    pub k: i32,
    #[offset(4)]
    #[byte_size(32)]
    #[array_len(32)]
    pub buf: Box<[i8]>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: Ptr<i8> = libcc2rs::c_malloc((64_usize)).reinterpret_cast::<i8>();
    let mut b: Ptr<i8> = libcc2rs::c_malloc((64_usize)).reinterpret_cast::<i8>();
    let c: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let s: Value<S> = <Value<S>>::default();
    printf!(
        b"%d %d %d %d\n",
        ({ overlap_0((a).clone(), (b).clone(), 64_usize,) }),
        ({ overlap_0((a).clone(), a.offset((8) as isize), 64_usize,) }),
        ({ overlap_0(c.decay(), (a).clone(), 64_usize,) }),
        ({ overlap_0(array_field_ptr!(s.as_pointer(), buf), c.decay(), 32_usize,) })
    );
    printf!(
        b"%d\n",
        ((((((a).clone() - (b).clone()) as i64) as isize)
            == (({ (a.to_int() as i64) } - { (b.to_int() as i64) }) as isize)) as i32)
    );
    printf!(
        b"%d\n",
        ((((((a).clone() - (b).clone()) as i64) + (((b).clone() - (a).clone()) as i64)) == 0_i64)
            as i32)
    );
    let mut end: Ptr<i8> = a.offset((64) as isize);
    printf!(b"%td\n", ((end).clone() - (a).clone()) as i64);
    printf!(
        b"%d\n",
        ((((((a).clone() - Ptr::<i8>::null()) as i64) as usize) == (a.to_int() as usize)) as i32)
    );
    libcc2rs::c_free(((a).to_any()));
    libcc2rs::c_free(((b).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
