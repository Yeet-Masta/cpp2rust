#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 1;
    ::libcc2rs::atomic_store_unsafe((&mut x as *mut i32), 5);
    let mut y: i32 = ::libcc2rs::atomic_load_unsafe((&mut x as *mut i32));
    {
        let __p = (&mut x as *mut i32);
        let __a = 3;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a));
    };
    let mut z: i32 = {
        let __p = (&mut x as *mut i32);
        let __a = 1;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).1
    };
    let mut old: i32 = {
        let __p = (&mut x as *mut i32);
        let __a = 10;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a)).0
    };
    let mut e: i32 = 19;
    let mut ok: i32 = (::libcc2rs::atomic_compare_exchange_unsafe(
        (&mut x as *mut i32),
        (&mut e as *mut i32),
        100,
    ) as i32);
    let mut ok2: i32 = ({
        let mut __e = 100;
        ::libcc2rs::atomic_compare_exchange_unsafe((&mut x as *mut i32), &mut __e, 7)
    } as i32);
    ::libcc2rs::atomic_fence();
    ::libcc2rs::atomic_fence();
    let mut v: i32 = {
        let mut __e = 7;
        ::libcc2rs::atomic_compare_exchange_unsafe((&mut x as *mut i32), &mut __e, 8);
        __e
    };
    let mut w: i32 = ::libcc2rs::atomic_exchange_unsafe((&mut x as *mut i32), 2);
    let mut q: u32 = 240_u32;
    {
        let __p = (&mut q as *mut u32);
        let __a = 60_u32;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u32| __v & __a);
    };
    {
        let __p = (&mut q as *mut u32);
        let __a = 1_u32;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u32| __v | __a);
    };
    {
        let __p = (&mut q as *mut u32);
        let __a = 3_u32;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u32| !(__v & __a));
    };
    {
        let __p = (&mut q as *mut u32);
        let __a = 5_u32;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u32| __v ^ __a);
    };
    let mut l: i32 = 3;
    let mut r: i32 = 0_i32;
    (&mut r as *mut i32).write(::libcc2rs::atomic_load_unsafe((&mut l as *mut i32)));
    ::libcc2rs::atomic_store_unsafe((&mut l as *mut i32), (&mut x as *mut i32).read());
    ::libcc2rs::atomic_exchange_unsafe((&mut l as *mut i32), 9);
    ::libcc2rs::atomic_store_unsafe((&mut r as *mut i32), 0_i32);
    libc::printf(
        (c"%d %d %d %d %d %d %d %u %d %d %d\n".as_ptr().cast_mut()).cast_const()
            as *const libc::c_char,
        (x),
        (y),
        (z),
        (old),
        (ok),
        (ok2),
        ((v) + (w)),
        (q),
        (l),
        (r),
        (e),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
