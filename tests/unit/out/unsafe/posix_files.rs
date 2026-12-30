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
    let mut dir: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    libc::snprintf(
        dir.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"/tmp/cpp2rust_posix_%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::getpid()) as i32),
    );
    libc::mkdir(((dir.as_mut_ptr()).cast_const()), (493_u32));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::chdir(((dir.as_mut_ptr()).cast_const()))),
    );
    let mut cwd: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    libc::getcwd(
        (cwd.as_mut_ptr()),
        (::std::mem::size_of::<[libc::c_char; 256]>()),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strcmp(
            ((cwd.as_mut_ptr()).cast_const()),
            ((dir.as_mut_ptr()).cast_const()),
        )),
        ((((libc::getcwd((cwd.as_mut_ptr()), (3_usize))).is_null())
            && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))) as i32),
    );
    let mut own: *mut libc::c_char = libc::getcwd((std::ptr::null_mut()), (0_usize));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strcmp(((own).cast_const()), ((dir.as_mut_ptr()).cast_const()))),
    );
    c_free((own as *mut ::libc::c_void));
    let mut fd: i32 = libc::open(
        (c"a".as_ptr().cast_mut()).cast_const() as *const i8,
        (((::libc::O_CREAT) | (::libc::O_RDWR)) | (::libc::O_TRUNC)) as i32,
        (420),
    );
    libc::write(
        (fd),
        (c"hello world".as_ptr().cast_mut() as *const ::libc::c_void),
        (11_usize),
    );
    let mut copy: i32 = libc::dup((fd));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((copy) != (fd)) as i32),
        ((libc::write(
            (copy),
            (c"!".as_ptr().cast_mut() as *const ::libc::c_void),
            (1_usize),
        )) as i32),
    );
    libc::close((copy));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::fsync((fd))),
    );
    libc::close((fd));
    libc::unlink(((c"b".as_ptr().cast_mut()).cast_const()));
    libc::unlink(((c"s".as_ptr().cast_mut()).cast_const()));
    libc::unlink(((c"p".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::link(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((c"b".as_ptr().cast_mut()).cast_const()),
        )),
        (libc::symlink(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((c"s".as_ptr().cast_mut()).cast_const()),
        )),
        ((((libc::symlink(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((c"s".as_ptr().cast_mut()).cast_const()),
        )) == (-1_i32))
            && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EEXIST))) as i32),
    );
    let mut buf: [libc::c_char; 64] = [(0 as libc::c_char); 64];
    let mut n: isize = libc::readlink(
        ((c"s".as_ptr().cast_mut()).cast_const()),
        (buf.as_mut_ptr()),
        (::std::mem::size_of::<[libc::c_char; 64]>()),
    );
    buf[(n) as usize] = (0 as libc::c_char);
    libc::printf(
        (c"%s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (buf.as_mut_ptr()),
        (n as i32),
        ((libc::readlink(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            (buf.as_mut_ptr()),
            (4_usize),
        )) as i32),
    );
    let mut st: ::libc::stat = std::mem::zeroed();
    let mut ln: ::libc::stat = std::mem::zeroed();
    libc::stat(
        ((c"s".as_ptr().cast_mut()).cast_const()),
        (&mut st as *mut ::libc::stat),
    );
    libc::lstat(
        ((c"s".as_ptr().cast_mut()).cast_const()),
        (&mut ln as *mut ::libc::stat),
    );
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((st.st_mode) & (61440_u32)) == ((32768) as u32)) as i32),
        ((((ln.st_mode) & (61440_u32)) == ((40960) as u32)) as i32),
        (st.st_nlink as i32),
        (st.st_size as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::truncate(
            ((c"a".as_ptr().cast_mut()).cast_const()),
            (5 as ::libc::off_t),
        )),
    );
    libc::stat(
        ((c"a".as_ptr().cast_mut()).cast_const()),
        (&mut st as *mut ::libc::stat),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (st.st_size as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::chmod(((c"a".as_ptr().cast_mut()).cast_const()), (384_u32))),
    );
    libc::stat(
        ((c"a".as_ptr().cast_mut()).cast_const()),
        (&mut st as *mut ::libc::stat),
    );
    libc::printf(
        (c"%o\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((st.st_mode) & (511_u32)),
    );
    let mut t: [::libc::timespec; 2] = [
        ({
            let mut __record: ::libc::timespec = std::mem::zeroed();
            __record.tv_sec = (100 as ::libc::time_t);
            __record.tv_nsec = 5_i64;
            __record
        }),
        ({
            let mut __record: ::libc::timespec = std::mem::zeroed();
            __record.tv_sec = (200 as ::libc::time_t);
            __record.tv_nsec = 123456789_i64;
            __record
        }),
    ];
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::utimensat(
            (-100_i32),
            ((c"a".as_ptr().cast_mut()).cast_const()),
            ((t.as_mut_ptr()).cast_const()),
            (0),
        )),
    );
    libc::stat(
        ((c"a".as_ptr().cast_mut()).cast_const()),
        (&mut st as *mut ::libc::stat),
    );
    libc::printf(
        (c"%ld %ld %ld %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((*(&mut st as *mut ::libc::stat)).st_mtime) as i64),
        ((*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).cast::<::libc::timespec>()).tv_nsec
            as i64),
        (((*(&mut st as *mut ::libc::stat)).st_atime) as i64),
        ((*(&raw mut (*(&mut st as *mut ::libc::stat)).st_atime).cast::<::libc::timespec>()).tv_nsec
            as i64),
    );
    (*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).cast::<::libc::timespec>()).tv_nsec =
        7_i64;
    (*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).cast::<::libc::timespec>())
        .tv_sec
        .postfix_inc();
    let mut pt: *mut ::libc::timespec =
        (&mut (*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime).cast::<::libc::timespec>())
            as *mut ::libc::timespec);
    libc::printf(
        (c"%ld %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*pt).tv_nsec as i64),
        ((*pt).tv_sec as i64),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::access(((c"a".as_ptr().cast_mut()).cast_const()), (4))),
        (libc::access(((c"zz".as_ptr().cast_mut()).cast_const()), (0))),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::mkfifo(((c"p".as_ptr().cast_mut()).cast_const()), (384_u32))),
    );
    libc::lstat(
        ((c"p".as_ptr().cast_mut()).cast_const()),
        (&mut st as *mut ::libc::stat),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((st.st_mode) & (61440_u32)) == ((4096) as u32)) as i32),
    );
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((libc::getpid()) > (0)) as i32),
        (((libc::getppid()) >= (0)) as i32),
        (((libc::getuid()) == (libc::geteuid())) as i32),
    );
    libc::unlink(((c"a".as_ptr().cast_mut()).cast_const()));
    libc::unlink(((c"b".as_ptr().cast_mut()).cast_const()));
    libc::unlink(((c"s".as_ptr().cast_mut()).cast_const()));
    libc::unlink(((c"p".as_ptr().cast_mut()).cast_const()));
    libc::chdir(((c"/".as_ptr().cast_mut()).cast_const()));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::rmdir(((dir.as_mut_ptr()).cast_const()))),
        (libc::chdir(((dir.as_mut_ptr()).cast_const()))),
    );
    let mut v: ::libc::statvfs = std::mem::zeroed();
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::statvfs(
            ((c"/".as_ptr().cast_mut()).cast_const()),
            (&mut v as *mut ::libc::statvfs),
        )),
        (((v.f_blocks) > (0_u64)) as i32),
        (((v.f_frsize) > (0_u64)) as i32),
    );
    libc::umask((18_u32));
    libc::printf(
        (c"%o\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::umask((18_u32))),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
