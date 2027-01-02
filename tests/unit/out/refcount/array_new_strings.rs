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
#[byte_size(12)]
pub struct Aggr {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
    #[offset(8)]
    pub c: i32,
}
thread_local!(
    pub static c0_0: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::alloc_array(Box::<[_]>::from([
        103_i8, 108_i8, 111_i8, 98_i8, 97_i8, 108_i8, 0_i8,
    ]))));
);
thread_local!(
    pub static w0_1: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::alloc_array(Box::<[_]>::from([
        119_i32, 105_i32, 100_i32, 101_i32, 0_i32,
    ]))));
);
thread_local!(
    pub static g1_2: Value<Ptr<Aggr>> =
        Rc::new(RefCell::new(Ptr::alloc_array(Box::<[_]>::from([
            Aggr { a: 1, b: 2, c: 3 },
            Aggr {
                a: 4,
                b: 0_i32,
                c: 0_i32,
            },
        ]))));
);
thread_local!(
    pub static g2_3: Value<Ptr<i32>> =
        Rc::new(RefCell::new(Ptr::alloc_array(Box::<[_]>::from([1, 2, 3]))));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut __bytes = (*c0_0.with(Value::clone).borrow()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(
        b"%ls %d %d\n",
        (*w0_1.with(Value::clone).borrow()).clone(),
        field!(elem!(*g1_2.with(Value::clone).borrow(), 1), a).read(),
        field!(elem!(*g1_2.with(Value::clone).borrow(), 1), c).read()
    );
    printf!(b"%d\n", elem!(*g2_3.with(Value::clone).borrow(), 2).read());
    let mut d1: Ptr<i8> = Ptr::alloc_array(Box::<[_]>::from([102_i8, 111_i8, 111_i8, 0_i8]));
    let mut d2: Ptr<i8> = Ptr::alloc_array(Box::<[_]>::from([
        102_i8, 111_i8, 111_i8, 0_i8, 0_i8, 0_i8, 0_i8, 0_i8,
    ]));
    let mut d3: Ptr<i8> =
        Ptr::alloc_array(Box::<[_]>::from([97_i8, 98_i8, 0_i8, 0_i8, 0_i8, 0_i8]));
    let mut n: i32 = 5;
    let mut d4: Ptr<i8> = {
        let __n = (n as usize) as usize;
        let __first = Ptr::alloc_array(
            (0..__n)
                .map(|_| <i8 as ZeroInitialization>::zero_init())
                .collect::<Box<[i8]>>(),
        );
        assert!(__n >= 4);
        {
            let __p = __first.clone().offset(0 as isize);
            (__p.clone()).write(120_i8);
        }
        {
            let __p = __first.clone().offset(1 as isize);
            (__p.clone()).write(121_i8);
        }
        {
            let __p = __first.clone().offset(2 as isize);
            (__p.clone()).write(122_i8);
        }
        for __i in 3..__n {
            let __p = __first.clone().offset(__i as isize);
            (__p.clone()).write(0_i8);
        }
        __first
    };
    {
        let mut __bytes = (d1).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut __bytes = (d2).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut __bytes = (d3).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut __bytes = (d4).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    elem!(d2, 3).write('x' as i8);
    {
        let mut __bytes = (d2).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let mut m: Ptr<Box<[i8]>> = Ptr::alloc_array(Box::<[_]>::from([
        i8::array_from_literal(b"abc\0"),
        i8::array_from_literal(b"de\0\0"),
    ]));
    {
        let mut __bytes = (m.offset((0) as isize).decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut __bytes = (m.offset((1) as isize).decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(b"%d\n", (elem!(d4, 4).read()) as i32);
    (*c0_0.with(Value::clone).borrow()).delete();
    (*w0_1.with(Value::clone).borrow()).delete();
    (*g1_2.with(Value::clone).borrow()).delete();
    (*g2_3.with(Value::clone).borrow()).delete();
    d1.delete();
    d2.delete();
    d3.delete();
    d4.delete();
    m.delete();
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = c0_0.with(|_| ());
    let _ = w0_1.with(|_| ());
    let _ = g1_2.with(|_| ());
    let _ = g2_3.with(|_| ());
}
