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
pub static mut count_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn on_alarm_2(mut s: i32) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        s,
    );
}
pub unsafe fn on_user_3(mut s: i32) {
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut count_1));
        let __a = if ((s) == (10)) { 1 } else { 10 };
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v + __a);
    };
}
pub unsafe fn twice_4(mut x: i32) -> i32 {
    return ((2) * (x));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe((14), (Some(on_alarm_2 as unsafe fn(i32)))))
            .is_none()) as i32),
    );
    libcc2rs::alarm((1_u32));
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
    ) != 0)
    {}
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        )) == (14)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe((10), (Some(on_user_3 as unsafe fn(i32)))))
            .is_none()) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe(
            (12),
            (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize)),
        ))
        .is_none()) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::raise_signal_unsafe((10))),
        (libcc2rs::raise_signal_unsafe((12))),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut count_1)),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe((12), (Some(on_user_3 as unsafe fn(i32)))))
            == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize))) as i32),
    );
    libc::kill((libc::getpid()), (12));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut count_1)),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe((10), (Some(on_alarm_2 as unsafe fn(i32)))))
            == (Some(on_user_3 as unsafe fn(i32)))) as i32),
    );
    libcc2rs::raise_signal_unsafe((10));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut count_1)),
        )),
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        )) == (10)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe(
            (10),
            (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize)),
        )) == (Some(on_alarm_2 as unsafe fn(i32)))) as i32),
    );
    libcc2rs::raise_signal_unsafe((10));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe(
            (10),
            (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(0 as usize)),
        )) == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize))) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libcc2rs::set_signal_handler_unsafe((1000), (Some(on_user_3 as unsafe fn(i32)))))
            == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize)))
            as i32),
    );
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        0,
    );
    libcc2rs::alarm((1_u32));
    let mut left: u32 = libcc2rs::without_turn(|| libcc2rs::sleep((5_u32)));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((left) >= (3_u32)) as i32),
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut flag_0)),
        )) != (0)) as i32),
    );
    libcc2rs::alarm((1_u32));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::pause()),
    );
    let mut address: usize =
        (std::mem::transmute::<Option<unsafe fn(i32)>, usize>(Some(on_user_3 as unsafe fn(i32)))
            as usize);
    let mut f: Option<unsafe fn(i32)> =
        std::mem::transmute::<usize, Option<unsafe fn(i32)>>(address as usize);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((f) == (Some(on_user_3 as unsafe fn(i32)))) as i32),
        (((address) != (0_usize)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const flag_0);
    std::cell::LazyCell::force(&*&raw const count_1);
}
