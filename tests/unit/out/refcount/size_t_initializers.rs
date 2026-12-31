extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct A {
    #[offset(0)]
    pub c: usize,
    #[offset(8)]
    pub d: usize,
    #[offset(16)]
    #[byte_size(16)]
    #[array_len(2)]
    pub e: Box<[usize]>,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        {
            A {
                c: (3_u64 as usize),
                d: (4_u64 as usize),
                e: Box::<[_]>::from([(1_u64 as usize), (2_u64 as usize)]),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct G {
    #[offset(0)]
    pub a: usize,
    #[offset(8)]
    pub b: u64,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: A = <A>::default();
    let mut g: G = G {
        a: (7_u64 as usize),
        b: (8_usize as u64),
    };
    let mut p: Ptr<usize> = Ptr::alloc((5_u64 as usize));
    let mut z: usize = (6_u64 as usize);
    let l: Value<FnPtr<fn() -> usize>> = Rc::new(RefCell::new(lambda!(
        {
            let q: Value<usize> = Rc::new(RefCell::new((9_u64 as usize)));
        },
        || -> usize {
            return (*q.borrow());
        }
    )));
    printf!(
        b"%zu %zu %zu %zu %zu %lu %zu %zu\n",
        a.c,
        a.d,
        a.e[(1) as usize],
        (p.read()),
        g.a,
        g.b,
        z,
        ({ (*l.borrow()).call() })
    );
    p.delete();
    0
}
pub fn __cpp2rust_init_globals() {}
