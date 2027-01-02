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
    let mut fns: [Option<unsafe fn(*mut libc::c_char) -> *mut libc::c_char>; 2] = [
        Some(__xpg_basename_pointer_0 as unsafe fn(*mut libc::c_char) -> *mut libc::c_char),
        Some(dirname_pointer_1 as unsafe fn(*mut libc::c_char) -> *mut libc::c_char),
    ];
    let mut a: [libc::c_char; 14] = std::mem::transmute(*b"/usr/lib/x.so\0");
    let mut b: [libc::c_char; 14] = std::mem::transmute(*b"/usr/lib/x.so\0");
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (fns[(0) as usize]).unwrap()(a.as_mut_ptr()),
        (fns[(1) as usize]).unwrap()(b.as_mut_ptr()),
    );
    let mut d: Option<unsafe fn(i32, i32) -> libcc2rs::DivResult<i32>> =
        Some(div_pointer_2 as unsafe fn(i32, i32) -> libcc2rs::DivResult<i32>);
    let mut r: libcc2rs::DivResult<i32> = (d).unwrap()(17, 5);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        r.quot,
        r.rem,
    );
    let mut ld: Option<unsafe fn(i64, i64) -> libcc2rs::DivResult<i64>> =
        Some(ldiv_pointer_3 as unsafe fn(i64, i64) -> libcc2rs::DivResult<i64>);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (ld).unwrap()(100_i64, 7_i64).rem,
    );
    let mut hs: Option<unsafe fn(libcc2rs::Entry, u32) -> *mut libcc2rs::Entry> =
        Some(hsearch_pointer_4 as unsafe fn(libcc2rs::Entry, u32) -> *mut libcc2rs::Entry);
    libcc2rs::hcreate(10_usize);
    let mut e: libcc2rs::Entry = {
        let mut __record: libcc2rs::Entry = libcc2rs::Entry {
            key: std::ptr::null_mut(),
            data: std::ptr::null_mut(),
        };
        __record.key = c"k".as_ptr().cast_mut();
        __record.data = c"v".as_ptr().cast_mut() as *mut ::libc::c_void;
        __record
    };
    (hs).unwrap()(e, 1_u32);
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*(hs).unwrap()(e, 0_u32)).data as *mut libc::c_char,
    );
    libcc2rs::hdestroy();
    let mut gl: Option<unsafe fn(*mut *mut libc::c_char, *mut usize, *mut ::libc::FILE) -> isize> =
        Some(
            getline_pointer_5
                as unsafe fn(*mut *mut libc::c_char, *mut usize, *mut ::libc::FILE) -> isize,
        );
    let mut line: *mut libc::c_char = std::ptr::null_mut();
    let mut n: usize = 0_usize;
    let mut f: *mut ::libc::FILE = libc::tmpfile();
    libc::fputs((c"one\ntwo\n".as_ptr().cast_mut()).cast_const(), f);
    libc::rewind(f);
    'loop_: while ((gl).unwrap()(&mut line as *mut *mut libc::c_char, &mut n as *mut usize, f))
        > (0_isize)
    {
        libc::printf(
            (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            line,
        );
    }
    c_free(line as *mut ::libc::c_void);
    libc::fclose(f);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        8_usize as i32,
    );
    return 0;
}
pub unsafe fn __xpg_basename_pointer_0(mut arg0: *mut libc::c_char) -> *mut libc::c_char {
    return libcc2rs::basename(arg0);
}
pub unsafe fn dirname_pointer_1(mut arg0: *mut libc::c_char) -> *mut libc::c_char {
    return libc::dirname(arg0);
}
pub unsafe fn div_pointer_2(mut arg0: i32, mut arg1: i32) -> libcc2rs::DivResult<i32> {
    return libcc2rs::DivResult {
        quot: (arg0) / (arg1),
        rem: (arg0) % (arg1),
    };
}
pub unsafe fn ldiv_pointer_3(mut arg0: i64, mut arg1: i64) -> libcc2rs::DivResult<i64> {
    return libcc2rs::DivResult {
        quot: (arg0) / (arg1),
        rem: (arg0) % (arg1),
    };
}
pub unsafe fn hsearch_pointer_4(mut arg0: libcc2rs::Entry, mut arg1: u32) -> *mut libcc2rs::Entry {
    return libcc2rs::hsearch(arg0, arg1);
}
pub unsafe fn getline_pointer_5(
    mut arg0: *mut *mut libc::c_char,
    mut arg1: *mut usize,
    mut arg2: *mut ::libc::FILE,
) -> isize {
    return libc::getline(arg0, arg1, arg2);
}
pub unsafe fn __cpp2rust_init_globals() {}
