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
    let mut b: [libc::c_char; 8] = std::mem::transmute(*b"ab\0cd\0\0\0");
    let mut o: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut f: *mut ::libc::FILE = libc::fmemopen(
        (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
        8_usize as usize,
        (c"r".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c_fread(
            (o.as_mut_ptr() as *mut ::libc::c_void),
            (1_usize),
            (16_usize),
            (f),
        )),
    );
    libc::fseek((f), (0_i64) as ::libc::c_long, (::libc::SEEK_END));
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::ftell((f)) as i64),
    );
    libc::fclose((f));
    f = libc::fmemopen(
        (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
        8_usize as usize,
        (c"r+".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c_fread(
            (o.as_mut_ptr() as *mut ::libc::c_void),
            (1_usize),
            (16_usize),
            (f),
        )),
    );
    libc::fseek((f), (0_i64) as ::libc::c_long, (::libc::SEEK_END));
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::ftell((f)) as i64),
    );
    libc::fclose((f));
    f = libc::fmemopen(
        (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
        8_usize as usize,
        (c"w".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::strlen(((b.as_mut_ptr()).cast_const()))) as i32),
    );
    libc::fputs(((c"xyzxyzxyzxyz".as_ptr().cast_mut()).cast_const()), (f));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fflush((f))),
    );
    libc::fclose((f));
    c_fwrite(
        (b.as_mut_ptr() as *const ::libc::c_void),
        (1_usize),
        (8_usize),
        (c_stdout()),
    );
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    f = libc::fmemopen(
        (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
        8_usize as usize,
        (c"a".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::ftell((f)) as i64),
    );
    libc::fclose((f));
    libc::strcpy(
        (b.as_mut_ptr()),
        ((c"abc".as_ptr().cast_mut()).cast_const()),
    );
    f = libc::fmemopen(
        (b.as_mut_ptr() as *mut ::libc::c_void) as *mut ::libc::c_void,
        8_usize as usize,
        (c"a+".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    libc::fputs(((c"de".as_ptr().cast_mut()).cast_const()), (f));
    libc::fclose((f));
    libc::puts(((b.as_mut_ptr()).cast_const()));
    f = libc::fmemopen(
        (0 as *mut ::libc::c_void) as *mut ::libc::c_void,
        8_usize as usize,
        (c"w+".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
    );
    libc::fputs(((c"hello".as_ptr().cast_mut()).cast_const()), (f));
    libc::rewind((f));
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fgets((o.as_mut_ptr()), (16), (f))),
    );
    libc::fclose((f));
    let mut p: *mut libc::c_char = std::ptr::null_mut();
    let mut n: usize = 0_usize;
    f = libc::open_memstream(
        (&mut p as *mut *mut libc::c_char) as *mut *mut libc::c_char,
        (&mut n as *mut usize) as *mut usize,
    );
    libc::fprintf(
        f as *mut ::libc::FILE,
        (c"%d-%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (5),
        (c"xx".as_ptr().cast_mut()),
    );
    libc::fflush((f));
    libc::printf(
        (c"%s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p),
        (n),
    );
    libc::fputs(((c"more".as_ptr().cast_mut()).cast_const()), (f));
    libc::fseek((f), (1_i64) as ::libc::c_long, (::libc::SEEK_SET));
    libc::fflush((f));
    libc::printf(
        (c"%s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p),
        (n),
    );
    libc::fclose((f));
    libc::printf(
        (c"%s %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p),
        (n),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
