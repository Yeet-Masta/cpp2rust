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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct A {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub m: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, n).write(n);
        field!(this, m).write(false as i32);
    }
}
thread_local!(
    pub static global_0: Value<A> = Rc::new(RefCell::new(A { n: 42, m: 1 }));
);
pub fn length_1() -> u32 {
    return if false { 42 } else { 1 } as u32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct View {
    #[offset(0)]
    pub len: i64,
    #[offset(8)]
    pub str: i8,
}
impl View {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: Ptr<i8>) {
        field!(this, len).write(({ length_1() }) as i64);
        field!(this, str).write(0_i8);
    }
}
pub fn pick_2(mut x: i32) -> i32 {
    {}
    return -x;
}
thread_local!(
    pub static ci_3: Value<i32> = Rc::new(RefCell::new(3 as i32));
);
pub fn dyn_4(mut v: i32) -> i32 {
    let mut k: i32 = 4 as i32;
    let mut n: i32 = { pick_2(6) };
    return ((({ local_5.with(|rc| *rc.borrow()).m } * 1000) + (k * 10)) + n) + v;
}
thread_local!(
    static local_5: Value<A> = Rc::new(RefCell::new(A { n: 5, m: 1 }));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut v: View = View {
        len: 42_i64,
        str: (0 as i8),
    };
    let mut arr: [A; 2] = [A { n: 1, m: 1 }, A { n: 2, m: 1 }];
    object!(automatic, A::constructor_1(3));
    printf!(
        b"%d %ld %d %d %d %d\n",
        { global_0.with(|rc| *rc.borrow()).m },
        v.len,
        arr[(1) as usize].m,
        { (*automatic.borrow()).m },
        ci_3.with(|rc| *rc.borrow()),
        { dyn_4(0,) }
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = global_0.with(|_| ());
    let _ = ci_3.with(|_| ());
}
