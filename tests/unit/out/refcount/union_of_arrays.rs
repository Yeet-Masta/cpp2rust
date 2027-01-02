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
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct U {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl U {
    pub fn b(this: Ptr<Self>) -> Ptr<Box<[u8]>> {
        this.reinterpret_cast::<u8>().to_array(4)
    }
    pub fn u(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let u: Value<U> = Rc::new(RefCell::new(<U>::default()));
    U::u(u.as_pointer()).write(16909060_u32);
    printf!(
        b"%d %d\n",
        (elem!(U::b(u.as_pointer()).decay(), 0_usize).read()) as i32,
        (elem!(U::b(u.as_pointer()).decay(), 3_usize).read()) as i32
    );
    elem!(U::b(u.as_pointer()).decay(), 1_usize).write(9_u8);
    printf!(b"%x\n", U::u(u.as_pointer()).read());
    let x: Value<u32> = Rc::new(RefCell::new(5_u32));
    let mut a: Ptr<Box<[u8]>> = (x.as_pointer()).reinterpret_cast::<u8>().to_array(4);
    elem!((a).decay(), 1_usize).write(1_u8);
    printf!(b"%u %zu\n", *x.borrow(), 4 as usize);
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct I {}
impl I {
    pub fn constructor_1(this: Ptr<Self>) {
        let z: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4, 5, 6])));
        let mut p: Ptr<Box<[Box<[i32]>]>> = z
            .decay()
            .reinterpret_cast::<i32>()
            .to_nested_array::<Box<[Box<[i32]>]>>(&[2, 3]);
        elem!((p).decay().offset(1_usize).decay(), 0_usize).with_mut(|__v| __v.postfix_inc());
        object!(c, Box<[Box<[i32]>]>, |c| {
            (c.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<Box<[i32]>> = (c.clone()).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((p.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        });
        printf!(
            b"%d %d\n",
            (*z.borrow())[(3) as usize],
            elem!(c.decay().offset(1_usize).decay(), 1_usize).read()
        );
        let mut q: Ptr<Box<[Box<[i32]>]>> = z
            .decay()
            .reinterpret_cast::<i32>()
            .to_nested_array::<Box<[Box<[i32]>]>>(&[2, 3]);
        printf!(b"%d\n", (q.read())[(1) as usize][(2) as usize]);
    }
}
thread_local!(
    pub static gi_0: Value<I> = Rc::new(RefCell::new({
        let __v: Value<I> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        I::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn __cpp2rust_init_globals() {
    let _ = gi_0.with(|_| ());
}
