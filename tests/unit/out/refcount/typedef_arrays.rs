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
pub struct S {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    pub b: i64,
}
thread_local!(
    pub static g_0: Value<Box<[S]>> = Rc::new(RefCell::new(
        (0..2).map(|_| <S>::default()).collect::<Box<[S]>>(),
    ));
);
thread_local!(
    pub static gi_1: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..3).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static gj_2: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(72)]
pub struct H {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(2)]
    pub t: Box<[S]>,
    #[offset(32)]
    #[byte_size(12)]
    #[array_len(3)]
    pub i: Box<[i32]>,
    #[offset(44)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub j: Box<[Box<[i32]>]>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut l: [S; 2] = [S { a: 0, b: 0_i64 }, <S>::default()];
    let mut i: [i32; 3] = [0_i32; 3];
    let j: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
    (*j.borrow_mut())[(1) as usize][(2) as usize] = 4;
    (*g_0.with(Value::clone).borrow_mut())[(1) as usize].a = 2;
    (*gi_1.with(Value::clone).borrow_mut())[(2) as usize] = 3;
    (*gj_2.with(Value::clone).borrow_mut())[(1) as usize][(1) as usize] = 5;
    field!(array_elem!(h_3.with(|v| v.as_pointer()), t, 1), b).write(6_i64);
    array_elem!(h_3.with(|v| v.as_pointer()), i, 2).write(7);
    (*h_3.with(Value::clone).borrow_mut()).j[(1) as usize][(2) as usize] = 8;
    l[(1) as usize].a = 9;
    printf!(
        b"%d %d %d %ld %d %d %d %d %d\n",
        {
            ({
                let __idx0 = (1) as usize;
                g_0.with(|rc| rc.borrow()[__idx0])
            })
            .a
        },
        ({
            let __idx0 = (2) as usize;
            gi_1.with(|rc| rc.borrow()[__idx0])
        }),
        ({
            let __idx0 = (1) as usize;
            let __idx1 = (1) as usize;
            gj_2.with(|rc| rc.borrow()[__idx0][__idx1])
        }),
        field!(array_elem!(h_3.with(|v| v.as_pointer()), t, 1), b).read(),
        (array_elem!(h_3.with(|v| v.as_pointer()), i, 2).read()),
        (*h_3.with(Value::clone).borrow()).j[(1) as usize][(2) as usize],
        l[(1) as usize].a,
        i[(2) as usize],
        (*j.borrow())[(1) as usize][(2) as usize]
    );
    0
}
thread_local!(
    static h_3: Value<H> = <Value<H>>::default();
);
pub fn __cpp2rust_init_globals() {
    let _ = g_0.with(|_| ());
    let _ = gi_1.with(|_| ());
    let _ = gj_2.with(|_| ());
}
