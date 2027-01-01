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
pub struct item {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    pub b: f64,
}
pub fn fill_0(mut base: AnyPtr, mut n: usize, mut size: usize, mut v: i32) {
    {
        let mut p: AnyPtr = (base).clone();
        'loop_: while ({ (p).clone() } < { base.offset(((n).wrapping_mul(size)) as isize) }) {
            'for_body: {
                {
                    (p).memset((v.postfix_inc()) as u8, (size));
                    ((p).clone())
                };
            }
            p += size;
        }
    }
}
pub fn id_1(mut p: AnyPtr) -> i32 {
    return ((p.offset((4) as isize)).reinterpret_cast::<i32>().read());
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct view {
    #[offset(0)]
    #[byte_size(8)]
    pub at: AnyPtr,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    let mut p: AnyPtr = (a.decay()).to_any();
    printf!(b"%d\n", ({ id_1((p).clone(),) }));
    p = p.offset((::std::mem::size_of::<i32>()) as isize);
    printf!(b"%d\n", (p.reinterpret_cast::<i32>().read()));
    p.postfix_inc();
    p += 3;
    printf!(b"%d\n", (p.reinterpret_cast::<i32>().read()));
    p -= 4;
    p.prefix_inc();
    p.prefix_dec();
    p.postfix_dec();
    p.prefix_inc();
    let mut end: AnyPtr = (a.decay().offset(4)).to_any();
    printf!(
        b"%td %d\n",
        ((end).clone() - (p).clone()) as i64,
        (({ (end).clone() } > { (p).clone() }) as i32)
    );
    let mut s: Ptr<item> = libcc2rs::c_malloc((16usize)).reinterpret_cast::<item>();
    field!(s, b).write(2.5_f64);
    let mut f: AnyPtr = (s).to_any();
    printf!(
        b"%g\n",
        ((f.offset((8_usize) as isize))
            .reinterpret_cast::<f64>()
            .read())
    );
    let mut back: Ptr<item> = (field_ptr!(s, b))
        .to_any()
        .offset(-((8_usize) as isize))
        .reinterpret_cast::<item>();
    field!(back, a).write(7);
    printf!(b"%d\n", field!(s, a).read());
    let bytes: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..6).map(|_| 0_u8).collect::<Box<[u8]>>()));
    ({ fill_0((bytes.decay()).to_any(), 3_usize, 2_usize, 5) });
    printf!(
        b"%d %d %d\n",
        ((*bytes.borrow())[(0) as usize] as i32),
        ((*bytes.borrow())[(3) as usize] as i32),
        ((*bytes.borrow())[(5) as usize] as i32)
    );
    let mut v: view = view {
        at: (a.decay()).to_any(),
    };
    v.at += 8;
    printf!(
        b"%d %zu %zu\n",
        (v.at.reinterpret_cast::<i32>().read()),
        1_usize,
        1_usize
    );
    let mut q: AnyPtr = v.at.offset(-((4) as isize));
    printf!(b"%d\n", (q.reinterpret_cast::<i32>().read()));
    libcc2rs::c_free(((s).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
