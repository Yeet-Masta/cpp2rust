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
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut argv: *mut *mut libc::c_char) -> i32 {
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::strcmp(
            (*libcc2rs::program_name_unsafe()).cast_const(),
            (*argv.offset((0) as isize)).cast_const(),
        ),
        ((libc::strchr(
            (*libcc2rs::program_short_name_unsafe()).cast_const(),
            '/' as i32,
        ))
        .is_null()) as i32,
    );
    libc::setenv(
        (c"TZ".as_ptr().cast_mut()).cast_const(),
        (c"EST5EDT".as_ptr().cast_mut()).cast_const(),
        1,
    );
    tzset_foreign();
    libc::printf(
        (c"%s %s %ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::tzname_unsafe())[(0) as usize],
        (*libcc2rs::tzname_unsafe())[(1) as usize],
        *libcc2rs::timezone_unsafe(),
        *libcc2rs::daylight_unsafe(),
    );
    libc::printf(
        (c"%s %ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::tzname_unsafe())[(0) as usize],
        *libcc2rs::timezone_unsafe(),
        *libcc2rs::daylight_unsafe(),
    );
    libcc2rs::math::lgamma(-0.5_f64);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *libcc2rs::signgam_unsafe(),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        {
            let mut __a: *const ::libc::in6_addr =
                &(*libcc2rs::in6addr_loopback_unsafe()) as *const ::libc::in6_addr;
            ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                [(0) as usize])
                == (0_u32))
                && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                    [(1) as usize])
                    == (0_u32))
                && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                    [(2) as usize])
                    == (0_u32))
                && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                    [(3) as usize])
                    == (htonl_foreign(1_u32)))) as i32
        },
        {
            let mut __a: *const ::libc::in6_addr =
                &(*libcc2rs::in6addr_any_unsafe()) as *const ::libc::in6_addr;
            ((((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                [(0) as usize])
                == (0_u32))
                && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                    [(1) as usize])
                    == (0_u32))
                && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                    [(2) as usize])
                    == (0_u32))
                && (((*(&raw mut (*(__a as *mut ::libc::in6_addr)).s6_addr).cast::<[u32; 4]>())
                    [(3) as usize])
                    == (0_u32))) as i32
        },
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*libcc2rs::environ_unsafe()) == (*libcc2rs::environ_unsafe())) as i32,
        (!((*(*libcc2rs::environ_unsafe()).offset((0) as isize)).is_null())) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*libcc2rs::single_threaded_unsafe()) as i32,
    );
    0
}
::libcc2rs::foreign_function_unsafe!(tzset_foreign = tzset() -> ());
::libcc2rs::foreign_function_unsafe!(htonl_foreign = htonl(a0: u32 , ) -> u32 );
pub unsafe fn __cpp2rust_init_globals() {}
