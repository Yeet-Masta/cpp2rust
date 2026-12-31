#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut flag_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut counter_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct device {
    pub status: u32,
    pub data: u32,
    pub regs: [u32; 4],
}
pub unsafe fn handler_2(mut s: i32) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        s,
    );
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1));
        let __a = 2;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v + __a);
    };
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1));
        let __a = 1 as i32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a));
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    handler_2(14);
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
    ) != 0)
    {}
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        )) == (14)) as i32),
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)),
        )),
    );
    let mut d: device = device {
        status: 1_u32,
        data: 2_u32,
        regs: [3_u32, 4_u32, 5_u32, 6_u32],
    };
    let mut p: *mut device = (&mut d as *mut device);
    let mut q: *mut device = p;
    {
        let __p = &mut (*p).status;
        let __a = 6_u32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: u32| __v | __a);
    };
    {
        let __a = {
            let __a = 9_u32;
            ::libcc2rs::volatile_store_unsafe(&mut (*p).regs[(1) as usize], __a.clone());
            __a
        };
        ::libcc2rs::volatile_store_unsafe(&mut (*p).regs[(2) as usize], __a)
    };
    ::libcc2rs::volatile_store_unsafe(&mut (*q).data, 7_u32);
    {
        let __p = &mut (*q).data;
        let __a = ::libcc2rs::volatile_load_unsafe(&mut (*q).status);
        ::libcc2rs::volatile_update_unsafe(__p, |__v: u32| __v.wrapping_add(__a));
    };
    let mut r: *mut u32 = (*p).regs.as_mut_ptr();
    {
        let __a = 1_u32;
        ::libcc2rs::volatile_store_unsafe(r.postfix_inc(), __a)
    };
    {
        let __p = r;
        let __a = 1 as u32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: u32| __v.wrapping_sub(__a));
    };
    {
        let __p = r.offset((2) as isize);
        let __a = 1;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: u32| __v << (__a as u32));
    };
    libc::printf(
        (c"%u %u %u %u %u %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut (*p).status)),
        (d.data),
        (::libcc2rs::volatile_load_unsafe(&mut d.regs[(0) as usize])),
        (::libcc2rs::volatile_load_unsafe(&mut d.regs[(1) as usize])),
        (::libcc2rs::volatile_load_unsafe(&mut d.regs[(2) as usize])),
        (::libcc2rs::volatile_load_unsafe((r.offset((2) as isize)))),
    );
    let mut pp: *mut i32 =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)) as *mut i32);
    let mut old: i32 = {
        let __p = (::libcc2rs::volatile_load_unsafe(&mut pp));
        let __a = 1 as i32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v.wrapping_sub(__a)).0
    };
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (old),
        (::libcc2rs::volatile_load_unsafe(::libcc2rs::volatile_load_unsafe(&mut pp))),
        (({
            let __a = 4;
            ::libcc2rs::volatile_store_unsafe(
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_1)),
                __a.clone(),
            );
            __a
        }) + (1)),
    );
    let mut x: f64 = 1.5_f64;
    {
        let __p = &mut x;
        let __a = 2_f64;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: f64| __v * __a);
    };
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut x)),
    );
    let mut b: bool = true;
    if (((::libcc2rs::volatile_load_unsafe(&mut b) as i32) != 0)
        && (!({
            let __a = false;
            ::libcc2rs::volatile_store_unsafe(&mut b, __a.clone());
            __a
        })))
    {
        libc::printf(
            (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (::libcc2rs::volatile_load_unsafe(&mut b) as i32),
        );
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const flag_0);
    std::cell::LazyCell::force(&*&raw const counter_1);
}
