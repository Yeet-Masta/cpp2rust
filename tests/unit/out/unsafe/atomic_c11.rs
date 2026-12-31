#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub refs: i32,
    pub next: *mut S,
    pub on: bool,
}
pub static mut small_0: std::cell::LazyCell<u8> = std::cell::LazyCell::new(|| unsafe { 250_u8 });
pub static mut arr_1: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [1, 2, 3, 4] });
pub static mut d_2: std::cell::LazyCell<f64> = std::cell::LazyCell::new(|| unsafe { 1.5_f64 });
pub static mut total_3: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| unsafe { 3_i64 });
pub unsafe fn get_4(mut p: *const i32) -> i32 {
    return ((::libcc2rs::atomic_load_unsafe((p as *const i32).cast_mut()))
        + (::libcc2rs::atomic_load_unsafe((p as *const i32).cast_mut())));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0));
        let __a = 10;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u8| ((__v as i32) + __a) as u8);
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::atomic_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0)),
        ) as i32),
    );
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0));
        let __a = 1 as u8;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u8| __v.wrapping_sub(__a));
    };
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0));
        let __a = 1 as u8;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: u8| __v.wrapping_sub(__a));
    };
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::atomic_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0)),
        ) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0));
            let __a = 1 as u8;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: u8| __v.wrapping_add(__a)).0
        } as i32),
    );
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut d_2));
        let __a = 3_f64;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: f64| __v * __a);
    };
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut d_2));
        let __a = 0.5_f64;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: f64| __v - __a);
    };
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::atomic_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut d_2)),
        )),
    );
    let mut s: S = S {
        refs: 1_i32,
        next: std::ptr::null_mut(),
        on: false,
    };
    let mut t: S = <S>::default();
    (&mut t.refs as *mut i32).write(5);
    (&mut t.next as *mut *mut S).write((&mut s as *mut S));
    ::libcc2rs::atomic_store_unsafe(&mut t.on, true);
    ::libcc2rs::atomic_store_unsafe(&mut s.next, (&mut t as *mut S));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::atomic_load_unsafe(&mut (*::libcc2rs::atomic_load_unsafe(&mut s.next)).refs)),
        ({
            let __p = (&mut t.refs as *mut i32);
            let __a = 1;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v.wrapping_sub(__a)).0
        }),
        ((((::libcc2rs::atomic_load_unsafe(&mut t.on) as i32) != 0)
            && (!(::libcc2rs::atomic_load_unsafe(&mut s.on)))) as i32),
    );
    let mut k: i32 = ({
        let __a = 9_i32;
        ::libcc2rs::atomic_store_unsafe(&mut s.refs, __a.clone());
        __a
    });
    {
        let __p = &mut s.refs;
        let __a = 2;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v << __a);
    };
    {
        let __p = &mut s.refs;
        let __a = 3;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v | __a);
    };
    {
        let __p = &mut s.refs;
        let __a = 10;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i32| __v % __a);
    };
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (k),
        (::libcc2rs::atomic_load_unsafe(&mut s.refs)),
        (get_4((&mut t.refs as *mut i32).cast_const())),
    );
    let mut p: *mut i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut arr_1)).as_mut_ptr();
    {
        let __p = &mut p;
        let __a = 1_isize;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: *mut i32| __v.offset((__a as isize) / 1));
    };
    {
        let __p = &mut p;
        let __a = 1_isize;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: *mut i32| __v.offset((__a as isize) / 1));
    };
    {
        let __p = &mut p;
        let __a = 1_isize;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: *mut i32| __v.offset((__a as isize) / 1));
    };
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*::libcc2rs::atomic_load_unsafe(&mut p)),
    );
    {
        let __p = &mut p;
        let __a = 1_isize;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: *mut i32| __v.offset(-(__a as isize) / 1));
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*::libcc2rs::atomic_load_unsafe(&mut p)),
        (*{
            let __p = (&mut p as *mut *mut i32);
            let __a = 1_i64;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: *mut i32| __v.offset((__a as isize) / 1)).0
        }),
    );
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_3));
        let __a = 2_i64;
        ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v / __a);
    };
    ::libcc2rs::atomic_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_3)),
        ((::libcc2rs::atomic_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_3)),
        )) + (::libcc2rs::atomic_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut small_0)),
        ) as i64)),
    );
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::atomic_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_3)),
        )),
    );
    let mut f: bool = false;
    'loop_: while ::libcc2rs::atomic_exchange_unsafe((&mut f as *mut bool), true) {}
    ::libcc2rs::atomic_store_unsafe((&mut f as *mut bool), false);
    if !(::libcc2rs::atomic_exchange_unsafe((&mut f as *mut bool), true)) {
        libc::printf((c"ok\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char);
    }
    let mut e: i32 = 1;
    'loop_: while !(::libcc2rs::atomic_compare_exchange_unsafe(
        (&mut s.refs as *mut i32),
        (&mut e as *mut i32),
        ((e) + (1)),
    )) {}
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::atomic_load_unsafe(&mut s.refs)),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const small_0);
    std::cell::LazyCell::force(&*&raw const arr_1);
    std::cell::LazyCell::force(&*&raw const d_2);
    std::cell::LazyCell::force(&*&raw const total_3);
}
