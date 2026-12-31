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
    let mut fds: [i32; 2] = [0_i32; 2];
    let mut n: i32 = -1_i32;
    if (libc::pipe((fds.as_mut_ptr())) != 0) {
        return 1;
    }
    libc::write(
        (fds[(1) as usize]),
        (c"hello".as_ptr().cast_mut() as *const ::libc::c_void),
        (5_usize),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::ioctl(
            fds[(0) as usize] as i32,
            21531_u64 as u64,
            (&mut n as *mut i32),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
    );
    let mut on: i32 = 1;
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::ioctl(
            fds[(0) as usize] as i32,
            21537_u64 as u64,
            (&mut on as *mut i32),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((libc::fcntl(fds[(0) as usize] as i32, 3 as i32)) & (::libc::O_NONBLOCK)) != (0))
            as i32),
    );
    let mut ws: ::libc::winsize = std::mem::zeroed();
    {
        let mut __tmp_0 = { ((&mut ws as *mut ::libc::winsize) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<::libc::winsize>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    let mut r: i32 = libc::ioctl(
        fds[(0) as usize] as i32,
        21523_u64 as u64,
        (&mut ws as *mut ::libc::winsize),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        ((((r) < (0)) && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOTTY))) as i32),
        (ws.ws_row as i32),
    );
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    r = libc::ioctl(fds[(0) as usize] as i32, 0_u64 as u64, (&mut n as *mut i32));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOTTY)) as i32),
    );
    r = libc::ioctl(fds[(0) as usize] as i32, 21585_u64 as u64);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        ((libc::fcntl(fds[(0) as usize] as i32, 1 as i32)) & (1)),
    );
    libc::close((fds[(0) as usize]));
    libc::close((fds[(1) as usize]));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
