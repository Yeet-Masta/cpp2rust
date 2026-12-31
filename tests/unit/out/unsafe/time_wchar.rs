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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: ::libc::time_t = (1000000000 as ::libc::time_t);
    let mut g: *mut ::libc::tm = libc::gmtime(((&mut t as *mut ::libc::time_t).cast_const()));
    libc::printf(
        (c"%d-%d-%d %d:%d:%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*g).tm_year) + (1900)),
        (((*g).tm_mon) + (1)),
        ((*g).tm_mday),
        ((*g).tm_hour),
        ((*g).tm_min),
        ((*g).tm_sec),
        ((*g).tm_wday),
        ((*g).tm_yday),
    );
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_api::asctime(((g).cast_const()))),
    );
    let mut a: ::libc::tm = ({
        let mut __record: ::libc::tm = std::mem::zeroed();
        __record.tm_mday = 40;
        __record.tm_mon = 13;
        __record.tm_year = 100;
        __record
    });
    let mut m: ::libc::time_t = libc::timegm((&mut a as *mut ::libc::tm));
    libc::printf(
        (c"%ld %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (m as i64),
        (a.tm_year),
        (a.tm_mon),
        (a.tm_mday),
    );
    let mut b: ::libc::tm = std::mem::zeroed();
    let mut end: *mut libc::c_char = libc::strptime(
        ((c"2024-02-29 rest".as_ptr().cast_mut()).cast_const()),
        ((c"%Y-%m-%d".as_ptr().cast_mut()).cast_const()),
        (&mut b as *mut ::libc::tm),
    );
    libc::printf(
        (c"%d %d %d [%s]\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.tm_year),
        (b.tm_mon),
        (b.tm_mday),
        (end),
    );
    b.tm_isdst = -1_i32;
    let mut loc: ::libc::time_t = libc::mktime((&mut b as *mut ::libc::tm));
    let mut back: *mut ::libc::tm =
        libc::localtime(((&mut loc as *mut ::libc::time_t).cast_const()));
    libc::printf(
        (c"%d %g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*back).tm_mday),
        (((loc) + (5 as ::libc::time_t)) as f64 - (loc) as f64),
        (((libcc2rs::c_api::clock()) >= (0_i64)) as i32),
    );
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libcc2rs::c_api::ctime(((&mut t as *mut ::libc::time_t).cast_const()))),
    );
    let mut w: [i32; 32] = [0_i32; 32];
    libcc2rs::c_api::wcscpy(
        (w.as_mut_ptr()),
        (([
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const()),
    );
    libcc2rs::c_api::wcscat(
        (w.as_mut_ptr()),
        (([
            32 as i32, 119 as i32, 111 as i32, 114 as i32, 108 as i32, 100 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const()),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::wcslen(((w.as_mut_ptr()).cast_const()))) as i32),
        (((libcc2rs::c_api::wcscmp(
            ((w.as_mut_ptr()).cast_const()),
            (([
                104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
            ]
            .as_ptr()
            .cast_mut())
            .cast_const()),
        )) > (0)) as i32),
        (libcc2rs::c_api::wcsncmp(
            ((w.as_mut_ptr()).cast_const()),
            (([104 as i32, 101 as i32, 108 as i32, 112 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const()),
            (3_usize),
        )),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((libcc2rs::c_api::wcschr(((w.as_mut_ptr()).cast_const()), (111 as i32)) as usize)
            .wrapping_sub(w.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32),
        ((((libcc2rs::c_api::wcsrchr(((w.as_mut_ptr()).cast_const()), (111 as i32)) as usize)
            .wrapping_sub(w.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32),
        ((((libcc2rs::c_api::wcsstr(
            ((w.as_mut_ptr()).cast_const()),
            (([119 as i32, 111 as i32, 114 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const()),
        ) as usize)
            .wrapping_sub(w.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as i32),
    );
    libcc2rs::c_api::wcsncpy(
        (w.as_mut_ptr()),
        (([97 as i32, 98 as i32, 0 as i32].as_ptr().cast_mut()).cast_const()),
        (4_usize),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (w[(3) as usize]),
        (w[(4) as usize]),
    );
    {
        let mut __tmp_0 = { w.as_mut_ptr() };
        std::slice::from_raw_parts_mut((__tmp_0), (3_usize)).fill((120 as i32));
        (__tmp_0)
    };
    {
        let mut __tmp_1 = { w.as_mut_ptr().offset((1) as isize) };
        std::ptr::copy_nonoverlapping(
            (([121 as i32, 122 as i32, 0 as i32].as_ptr().cast_mut()).cast_const()),
            (__tmp_1),
            (2_usize),
        );
        (__tmp_1)
    };
    libc::printf(
        (c"%lc%lc%lc %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (w[(0) as usize]),
        (w[(1) as usize]),
        (w[(2) as usize]),
        (libcc2rs::c_api::wmemcmp(
            ((w.as_mut_ptr()).cast_const()),
            (([120 as i32, 121 as i32, 0 as i32].as_ptr().cast_mut()).cast_const()),
            (2_usize),
        )),
        (((libc::wmemchr(((w.as_mut_ptr()).cast_const()), (122 as i32), (4_usize)))
            == (w.as_mut_ptr().offset((2) as isize))) as i32),
    );
    let mut e: *mut i32 = std::ptr::null_mut();
    let mut n: i64 = libcc2rs::c_api::wcstol(
        (([
            32 as i32, 32 as i32, 45 as i32, 52 as i32, 50 as i32, 32 as i32, 116 as i32,
            97 as i32, 105 as i32, 108 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const()),
        (&mut e as *mut *mut i32),
        (10),
    );
    libc::printf(
        (c"%ld %d %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        ((libc::wcslen(((e).cast_const()))) as i32),
        (libcc2rs::c_api::wcstod(
            (([49 as i32, 46 as i32, 53 as i32, 0 as i32]
                .as_ptr()
                .cast_mut())
            .cast_const()),
            (std::ptr::null_mut()),
        )),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (!(!(libcc2rs::ctype::iswalpha(((97 as i32) as u32)) != 0)) as i32),
        (!(!(libcc2rs::ctype::iswspace(((97 as i32) as u32)) != 0)) as i32),
        (libcc2rs::ctype::towupper(((98 as i32) as u32))),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
