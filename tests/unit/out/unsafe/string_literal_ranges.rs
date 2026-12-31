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
    {
        let mut __begin1: *const u8 = [97 as u8, 226 as u8, 130 as u8, 172 as u8, 0 as u8].as_ptr();
        let mut __end1: *const u8 = [97 as u8, 226 as u8, 130 as u8, 172 as u8, 0 as u8]
            .as_ptr()
            .offset((5_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: u8 = (*__begin1);
            libc::printf(c"%x ".as_ptr() as *const libc::c_char, (c as u32));
        }
    }
    {
        let mut __begin1: *const libc::c_char = c"abc".as_ptr();
        let mut __end1: *const libc::c_char = c"abc".as_ptr().offset((4_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char = (*__begin1);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    {
        let mut __begin1: *const u16 = [97 as u16, 98 as u16, 0 as u16].as_ptr();
        let mut __end1: *const u16 = [97 as u16, 98 as u16, 0 as u16]
            .as_ptr()
            .offset((3_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: u16 = (*__begin1);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, (c as i32));
        }
    }
    let r: *const [u8; 3] = &[120 as u8, 121 as u8, 0 as u8];
    libc::printf(
        c"%zu %x\n".as_ptr() as *const libc::c_char,
        (::std::mem::size_of::<[u8; 3]>()),
        ((*r)[(1) as usize] as u32),
    );
    {
        let mut __begin1: *const i32 = [113 as i32, 0 as i32].as_ptr();
        let mut __end1: *const i32 = [113 as i32, 0 as i32].as_ptr().offset((2_i64) as isize);
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: i32 = (*__begin1);
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (c));
        }
    }
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
