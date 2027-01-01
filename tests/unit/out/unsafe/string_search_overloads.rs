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
    let mut s: [libc::c_char; 19] = std::mem::transmute(*b"path/to/a file.txt\0");
    let mut c: *const libc::c_char = (s.as_mut_ptr()).cast_const();
    (*libc::strchr((s.as_mut_ptr()), ((' ' as libc::c_char) as i32))) = ('_' as libc::c_char);
    (*libc::strchr((s.as_mut_ptr()), (('.' as libc::c_char) as i32))) = (':' as libc::c_char);
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        (s.as_mut_ptr()),
        (libc::strchr((c), (('/' as libc::c_char) as i32)) as *const libc::c_char),
    );
    (*((libc::memchr(
        (s.as_mut_ptr() as *mut ::libc::c_void) as *const ::libc::c_void,
        (('f' as libc::c_char) as i32),
        (::std::mem::size_of::<[libc::c_char; 19]>()),
    )) as *mut libc::c_char)) = ('F' as libc::c_char);
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        (s.as_mut_ptr()),
        ((libc::memchr(
            (c as *const ::libc::c_void) as *const ::libc::c_void,
            (('t' as libc::c_char) as i32),
            (10_usize),
        ) as *const ::libc::c_void) as *const libc::c_char),
    );
    (*((libc::memchr(
        (s.as_mut_ptr() as *mut ::libc::c_void) as *const ::libc::c_void,
        (('F' as libc::c_char) as i32),
        usize::MAX,
    )) as *mut libc::c_char)) = ('G' as libc::c_char);
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        (s.as_mut_ptr()),
        ((libc::memchr(
            (c as *const ::libc::c_void) as *const ::libc::c_void,
            (('o' as libc::c_char) as i32),
            usize::MAX,
        )
        .cast_const()) as *const libc::c_char),
    );
    (*libc::strchr(
        ((s.as_mut_ptr()).cast_const()),
        (('/' as libc::c_char) as i32),
    )) = ('|' as libc::c_char);
    (*libc::strrchr(
        ((s.as_mut_ptr()).cast_const()),
        (('/' as libc::c_char) as i32),
    )) = ('!' as libc::c_char);
    libc::printf(
        c"%s %s %s\n".as_ptr() as *const libc::c_char,
        (s.as_mut_ptr()),
        (libc::strchr((c), (('a' as libc::c_char) as i32))),
        (libc::strrchr((c), (('t' as libc::c_char) as i32))),
    );
    (*libc::strrchr((s.as_mut_ptr()), (('t' as libc::c_char) as i32))) = ('T' as libc::c_char);
    (*libc::strstr((s.as_mut_ptr()), (c"to".as_ptr()))) = ('T' as libc::c_char);
    (*libc::strpbrk((s.as_mut_ptr()), (c"!|".as_ptr()))) = ('-' as libc::c_char);
    (*libc::strcasestr((s.as_mut_ptr()).cast_const(), (c"GILE".as_ptr()))) = ('g' as libc::c_char);
    libc::printf(
        c"%s %d\n".as_ptr() as *const libc::c_char,
        (s.as_mut_ptr()),
        (((libc::strchr((s.as_mut_ptr()), (('?' as libc::c_char) as i32))).is_null()) as i32),
    );
    (*((libc::memrchr(
        (s.as_mut_ptr() as *mut ::libc::c_void) as *const ::libc::c_void,
        (('T' as libc::c_char) as i32),
        (::std::mem::size_of::<[libc::c_char; 19]>()),
    )) as *mut libc::c_char)) = ('+' as libc::c_char);
    (*libc::strchrnul(
        (s.as_mut_ptr()).cast_const(),
        (('-' as libc::c_char) as i32),
    )) = (' ' as libc::c_char);
    libc::printf(
        c"%s %s\n".as_ptr() as *const libc::c_char,
        (s.as_mut_ptr()),
        (libcc2rs::unsafe_cstring::gnu_basename((c)).cast_const()),
    );
    let mut w: [i32; 10] = [
        119 as i32, 105 as i32, 100 as i32, 101 as i32, 32 as i32, 116 as i32, 101 as i32,
        120 as i32, 116 as i32, 0 as i32,
    ];
    (*libcc2rs::c_api::wcschr(((w.as_mut_ptr()).cast_const()), (32 as i32))) = (95 as i32);
    (*libc::wmemchr(((w.as_mut_ptr()).cast_const()), (120 as i32), (9_usize))) = (88 as i32);
    libc::printf(
        c"%ls %d\n".as_ptr() as *const libc::c_char,
        (w.as_mut_ptr()),
        (((libc::strchr((s.as_mut_ptr()), (0)))
            == (s
                .as_mut_ptr()
                .offset((libc::strlen(((s.as_mut_ptr()).cast_const()))) as isize)))
            as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
