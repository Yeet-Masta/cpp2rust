#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type color = u32;
pub const color_RED: color = 0;
pub const color_GREEN: color = 5;
pub const color_BLUE: color = 6;
pub type xy_enum = u32;
pub const xy_enum_X: xy_enum = 1;
pub const xy_enum_Y: xy_enum = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p {
    pub c: color,
    pub v: xy_enum,
}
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
    let mut c: color = color_RED;
    c = (((argc) + (7)) as color);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c as u32),
    );
    let mut v: xy_enum = (((xy_enum_X as i32) | (xy_enum_Y as i32)) as xy_enum);
    v = ((v as u32) | 8_u32) as xy_enum;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (v as u32),
    );
    v.postfix_inc();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (v as u32),
    );
    let mut q: p = p { c: 0_u32, v: 0_u32 };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (q.c as u32),
        (q.v as u32),
    );
    c = color_GREEN;
    c.postfix_inc();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((c as u32) == ((color_BLUE as i32) as u32)) as i32),
    );
    c = ((c as u32).wrapping_add(2_u32)) as color;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c as u32),
    );
    switch!(match (c as u32) {
        __v if __v == ((color_RED as i32) as u32) => {
            libc::puts(((c"r".as_ptr().cast_mut()).cast_const()));
            break;
        }
        __v if __v == 8_u32 => {
            libc::puts(((c"eight".as_ptr().cast_mut()).cast_const()));
            break;
        }
        _ => {
            libc::puts(((c"d".as_ptr().cast_mut()).cast_const()));
        }
    });
    let mut u: u32 = (v as u32);
    libc::printf(
        (c"%u %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (u),
        (if (((v as u32) & ((xy_enum_Y as i32) as u32)) != 0) {
            1
        } else {
            0
        }),
    );
    let mut arr: [i32; 7] = [0_i32; 7];
    arr[(color_BLUE as i32) as usize] = 3;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (arr[(color_BLUE as i32) as usize]),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
