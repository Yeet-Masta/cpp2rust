extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static a_0: Value<Box<[Box<[i8]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        i8::array_from_literal(b"123"),
        i8::array_from_literal(b"xyz"),
    ])));
);
thread_local!(
    pub static g_1: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2]),
        Box::<[_]>::from([3, 4]),
        Box::<[_]>::from([5, 6]),
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..6).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let h: Value<Box<[i32]>> = Rc::new(RefCell::new((0..6).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut __tmp_0 = { (b.decay()).to_any() };
        (__tmp_0).memcpy(&((a_0.with(|v| v.decay()).decay()).to_any()), 6_usize);
        (__tmp_0).clone()
    };
    printf!(b"%.6s\n", b.decay());
    {
        let mut __tmp_1 = { (h.decay()).to_any() };
        (__tmp_1).memcpy(
            &((g_1.with(|v| v.decay()).decay()).to_any()),
            ::std::mem::size_of::<[[i32; 2]; 3]>(),
        );
        (__tmp_1).clone()
    };
    printf!(b"%d\n", (*h.borrow())[(5) as usize]);
    {
        let mut __tmp_2 = { (h.decay()).to_any() };
        (__tmp_2).memcpy(
            &((g_1.with(|v| v.decay()).decay()).to_any()),
            (3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
        );
        (__tmp_2).clone()
    };
    printf!(b"%d\n", (*h.borrow())[(2) as usize]);
    {
        ((g_1.with(|v| v.decay()).decay()).to_any()).memcpy(
            &((h.decay()).to_any()),
            (5_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
        );
        (g_1.with(|v| v.decay()).decay()).to_any()
    };
    {
        ((g_1.with(|v| v.decay()).decay()).to_any()).memset(
            (0) as u8,
            (3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
        );
        (g_1.with(|v| v.decay()).decay()).to_any()
    };
    printf!(
        b"%d %d\n",
        {
            let __idx0 = (1) as usize;
            let __idx1 = (0) as usize;
            g_1.with(|rc| rc.borrow()[__idx0][__idx1])
        },
        {
            let __idx0 = (1) as usize;
            let __idx1 = (1) as usize;
            g_1.with(|rc| rc.borrow()[__idx0][__idx1])
        }
    );
    {
        ((g_1.with(|v| v.decay()).decay()).to_any())
            .memset((0) as u8, ::std::mem::size_of::<[[i32; 2]; 3]>());
        (g_1.with(|v| v.decay()).decay()).to_any()
    };
    printf!(b"%d\n", {
        let __idx0 = (2) as usize;
        let __idx1 = (1) as usize;
        g_1.with(|rc| rc.borrow()[__idx0][__idx1])
    });
    {
        let mut __tmp_3 = { (b.decay()).to_any() };
        (__tmp_3).memcpy(&((a_0.with(|v| v.decay()).decay()).to_any()), 4_usize);
        (__tmp_3).clone()
    };
    return (((*b.borrow())[(3) as usize] as i32) != ('x' as i32)) as i32;
}
pub fn __cpp2rust_init_globals() {
    let _ = a_0.with(|_| ());
    let _ = g_1.with(|_| ());
}
