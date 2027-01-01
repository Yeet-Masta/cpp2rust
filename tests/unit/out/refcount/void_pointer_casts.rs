extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn copy_0(mut dst: Ptr<i8>, mut src: AnyPtr, mut n: usize) {
    {
        let mut __tmp_0 = { (dst).to_any() };
        (__tmp_0).memcpy(&(src), n);
        (__tmp_0).clone()
    };
}
pub fn from_int_1(mut base: u64, mut delta: isize, mut to: Ptr<i8>) {
    {
        copy_0(
            (to).clone(),
            <AnyPtr>::from_int(((base).wrapping_add(delta as u64)) as usize),
            3_usize,
        )
    };
}
pub fn pick_2(mut b: bool, mut p: u64) -> AnyPtr {
    return if b {
        <AnyPtr>::from_int((p) as usize)
    } else {
        AnyPtr::default()
    };
}
pub fn put_3(mut op: usize, mut q: AnyPtr) {
    {
        let mut __tmp_1 = { <AnyPtr>::from_int(op) };
        (__tmp_1).memcpy(&(q), 2_usize);
        (__tmp_1).clone()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"abcdefg\0")));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 8])));
    {
        from_int_1(a.decay().to_int() as u64, 2_isize, b.decay())
    };
    {
        let mut __bytes = (b.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut __bytes = (({ pick_2(true, a.decay().to_int() as u64) }).reinterpret_cast::<i8>())
            .to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(b"%d\n", (({ pick_2(false, 1_u64,) }).is_null()) as i32);
    {
        put_3(
            (b.decay().offset((1) as isize)).to_int(),
            (a.decay()).to_any(),
        )
    };
    {
        let mut __bytes = (b.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
