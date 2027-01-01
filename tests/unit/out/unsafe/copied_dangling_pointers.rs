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
pub struct token {
    pub text: *const libc::c_char,
    pub length: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct parser {
    pub depth: i32,
    pub last: token,
    pub name: [libc::c_char; 8],
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut p: parser = parser {
        depth: 1,
        last: token {
            text: std::ptr::null(),
            length: 0,
        },
        name: std::mem::transmute(*b"parser\0\0"),
    };
    let mut text: *mut libc::c_char = (c_malloc((8_usize)) as *mut libc::c_char);
    libc::strcpy((text), ((c"create".as_ptr().cast_mut()).cast_const()));
    p.last.text = (text).cast_const();
    p.last.length = 6;
    c_free((text as *mut ::libc::c_void));
    let mut saved: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    {
        let mut __tmp_0 = { (saved.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_1 = { ((&mut p.last as *mut token) as *const ::libc::c_void) };
        if (::std::mem::size_of::<[libc::c_char; 16]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (::std::mem::size_of::<[libc::c_char; 16]>()),
            )
        }
        (__tmp_0)
    };
    {
        let mut __tmp_2 = { ((&mut p.last as *mut token) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_2) as *mut u8;
        for offset in 0..(::std::mem::size_of::<token>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_2)
    };
    p.last.text = (c"nested".as_ptr().cast_mut()).cast_const();
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p.last.text),
        (p.last.length),
    );
    {
        let mut __tmp_3 = { ((&mut p.last as *mut token) as *mut ::libc::c_void) };
        let mut __tmp_4 = { (saved.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[libc::c_char; 16]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_4),
                (__tmp_3),
                (::std::mem::size_of::<[libc::c_char; 16]>()),
            )
        }
        (__tmp_3)
    };
    libc::printf(
        (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p.last.length),
        (p.name.as_mut_ptr()),
    );
    let mut copy: parser = <parser>::default();
    {
        let mut __tmp_5 = {
            (((&mut copy as *mut parser) as *mut libc::c_char)
                .offset((::std::mem::offset_of!(parser, name)) as isize)
                as *mut ::libc::c_void)
        };
        let mut __tmp_6 = {
            (((&mut p as *mut parser) as *mut libc::c_char)
                .offset((::std::mem::offset_of!(parser, name)) as isize)
                as *const ::libc::c_void)
        };
        if (8_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_6), (__tmp_5), (8_usize))
        }
        (__tmp_5)
    };
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (copy.name.as_mut_ptr()),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
