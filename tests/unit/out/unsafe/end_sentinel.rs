#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn find_end_0(
    mut s: *const libc::c_char,
    mut end: *const libc::c_char,
) -> *const libc::c_char {
    if !(!(end).is_null()) {
        end = (-1_i32 as *const libc::c_char);
    }
    'loop_: while (((s) < (end))
        && (((*s) as i32) != 0)
        && ((((*s.offset((0) as isize)) as i32) != ('#' as i32))
            || (((*s.offset((1) as isize)) as i32) != ('#' as i32))))
    {
        s.postfix_inc();
    }
    return s;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut buf: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    libc::strcpy(
        (buf.as_mut_ptr()),
        ((c"local##id".as_ptr().cast_mut()).cast_const()),
    );
    libc::printf(
        (c"%td %td %td\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (if ((((find_end_0(
            (c"name##id".as_ptr().cast_mut()).cast_const(),
            std::ptr::null(),
        ) as usize)
            .wrapping_sub(((0 as *mut ::libc::c_void) as *const libc::c_char) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            > (0_i64))
        {
            1_isize
        } else {
            (0 as isize)
        }),
        (((find_end_0((buf.as_mut_ptr()).cast_const(), std::ptr::null()) as usize)
            .wrapping_sub(buf.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64),
        (((({
            let _s: *const libc::c_char = (buf.as_mut_ptr()).cast_const();
            let _end: *const libc::c_char = (buf.as_mut_ptr().offset((3) as isize)).cast_const();
            find_end_0(_s, _end)
        }) as usize)
            .wrapping_sub(buf.as_mut_ptr() as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((1 as *mut libc::c_char) < (buf.as_mut_ptr())) as i32),
        (((buf.as_mut_ptr()) < (-1_i32 as *mut libc::c_char)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
