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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub a: i16,
    #[offset(2)]
    pub b: i16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct F {
    #[offset(0)]
    #[bits(0, 5)]
    pub x: u32,
    #[offset(0)]
    #[bits(5, 27)]
    pub y: u32,
}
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
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
}
pub fn get_0(p: LvalueRef<Const<P>>) -> i32 {
    let p = p.const_cast();
    return ::libcc2rs::bytes_cast::<P, i32>(&{ p.read() }, 4, &[]);
}
thread_local!(
    pub static half_1: Value<f32> = Rc::new(RefCell::new(::libcc2rs::bytes_cast::<i32, f32>(
        &{ 1056964608 },
        4,
        &[],
    )));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let f: Value<f32> = Rc::new(RefCell::new(1.5_f32));
    printf!(
        b"%x %g\n",
        { ::libcc2rs::bytes_cast::<f32, u32>(&{ *f.borrow() }, 4, &[]) },
        ::libcc2rs::bytes_cast::<u64, f64>(&{ 4611686018427387904_u64 }, 8, &[])
    );
    let p: Value<P> = Rc::new(RefCell::new(::libcc2rs::bytes_cast::<i32, P>(
        &{ 131073 },
        4,
        &[],
    )));
    printf!(
        b"%d %d %d\n",
        { (*p.borrow()).a } as i32,
        { (*p.borrow()).b } as i32,
        { get_0(LvalueRef::bind(p.as_pointer()),) }
    );
    let a: Value<Box<[u8]>> = Rc::new(RefCell::new(::libcc2rs::bytes_cast::<f32, Box<[u8]>>(
        &{ *f.borrow() },
        4,
        &[4],
    )));
    printf!(
        b"%d %d\n",
        { (*a.borrow())[3_usize] } as i32,
        { (*a.borrow())[2_usize] } as i32
    );
    let mut b: F = ::libcc2rs::bytes_cast::<u32, F>(&{ 33_u32 }, 4, &[]);
    printf!(
        b"%u %u %g\n",
        b.x as i32,
        b.y as i32,
        half_1.with(|rc| *rc.borrow()) as f64
    );
    let c: Value<u8> = Rc::new(RefCell::new(1_u8));
    let mut t: bool = ::libcc2rs::bytes_cast::<u8, bool>(&{ *c.borrow() }, 1, &[]);
    let u: Value<U> = Rc::new(RefCell::new(::libcc2rs::bytes_cast::<f32, U>(
        &{ *f.borrow() },
        4,
        &[],
    )));
    printf!(b"%d %g\n", t as i32, (U::f(u.as_pointer()).read()) as f64);
    let s: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::from_string_literal(b"x")));
    let n: Value<u64> = Rc::new(RefCell::new(::libcc2rs::bytes_cast::<Ptr<i8>, u64>(
        &{ (*s.borrow()).clone() },
        8,
        &[],
    )));
    printf!(
        b"%s\n",
        ::libcc2rs::bytes_cast::<u64, Ptr<i8>>(&{ *n.borrow() }, 8, &[])
    );
    let mut q: P = *p.borrow();
    printf!(b"%d\n", q.b as i32);
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = half_1.with(|_| ());
}
