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
    let mut fd: i32 = libc::open(
        (c"cpp2rust_fcntl.tmp".as_ptr().cast_mut()).cast_const() as *const i8,
        (((::libc::O_RDWR) | (::libc::O_CREAT)) | (::libc::O_TRUNC)) as i32,
        (384),
    );
    if ((fd) < (0)) {
        return 1;
    }
    let mut d: i32 = libc::fcntl(fd as i32, 0 as i32, (50));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((d) >= (50)) as i32),
        (libc::fcntl(d as i32, 1 as i32)),
    );
    let mut e: i32 = libc::fcntl(fd as i32, 1030 as i32, (0));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((e) > (fd)) as i32),
        (libc::fcntl(e as i32, 1 as i32)),
    );
    let mut f: i32 = libc::dup((fd));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fcntl(f as i32, 1 as i32)),
    );
    libc::printf(
        (c"%zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::write(
            (d),
            (c"shared".as_ptr().cast_mut() as *const ::libc::c_void),
            (6_usize),
        )),
    );
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::lseek((fd), (0 as ::libc::off_t), (::libc::SEEK_CUR))) as i64),
    );
    let mut l: ::libc::flock = std::mem::zeroed();
    {
        let mut __tmp_0 = { ((&mut l as *mut ::libc::flock) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<::libc::flock>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    l.l_type = 1_i16;
    l.l_whence = 0_i16;
    l.l_len = (3 as ::libc::off_t);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fcntl(fd as i32, 6 as i32, (&mut l as *mut ::libc::flock))),
    );
    l.l_type = 0_i16;
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fcntl(fd as i32, 5 as i32, (&mut l as *mut ::libc::flock))),
        (((l.l_type as i32) == (2)) as i32),
    );
    let mut u: ::libc::flock = ({
        let mut __record: ::libc::flock = std::mem::zeroed();
        __record.l_type = 2_i16;
        __record
    });
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fcntl(fd as i32, 7 as i32, (&mut u as *mut ::libc::flock))),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::dup2((fd), (fd))) == (fd)) as i32),
        (libc::fcntl(fd as i32, 0 as i32, (-1_i32))),
    );
    libc::close((d));
    libc::close((e));
    libc::close((f));
    libc::close((fd));
    libc::unlink(((c"cpp2rust_fcntl.tmp".as_ptr().cast_mut()).cast_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
