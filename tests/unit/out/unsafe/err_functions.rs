#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn print_0(mut f: Option<unsafe fn(*const libc::c_char, Box<[VaArg]>)>) {
    (f).unwrap()(
        (c"%s %d".as_ptr().cast_mut()).cast_const(),
        Box::new([(c"message".as_ptr().cast_mut()).into(), (3).into()]),
    );
}
pub unsafe fn to_list_1(mut format: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut list: *const VaArg = ::std::ptr::null();
    list = __args.as_ptr();
    libcc2rs::unsafe_err::warnx((format), (list));
}
pub unsafe fn show_2(mut fd: i32) {
    let mut text: [libc::c_char; 256] = [(0 as libc::c_char); 256];
    let mut size: isize = libc::read(
        (fd),
        (text.as_mut_ptr() as *mut ::libc::c_void),
        ((::std::mem::size_of::<[libc::c_char; 256]>() as usize).wrapping_sub(1_usize)),
    );
    text[(size) as usize] = (('\0' as i32) as libc::c_char);
    libc::printf(
        (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::strchr(((text.as_mut_ptr()).cast_const()), (':' as i32))),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut fds: [i32; 2] = [0_i32; 2];
    if (((libc::pipe((fds.as_mut_ptr()))) != (0)) || ((libc::dup2((fds[(1) as usize]), (2))) < (0)))
    {
        return 1;
    }
    print_0(Some(
        warnx_pointer_3 as unsafe fn(*const libc::c_char, Box<[VaArg]>),
    ));
    libc::fflush((c_stderr()));
    show_2(fds[(0) as usize]);
    (*libcc2rs::cpp2rust_errno_unsafe()) = libc::ENOENT;
    print_0(Some(
        warn_pointer_4 as unsafe fn(*const libc::c_char, Box<[VaArg]>),
    ));
    show_2(fds[(0) as usize]);
    (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EACCES;
    libcc2rs::unsafe_err::warn((std::ptr::null()), Box::<[VaArg]>::from([]).iter());
    show_2(fds[(0) as usize]);
    print_0(Some(
        to_list_1 as unsafe fn(*const libc::c_char, Box<[VaArg]>),
    ));
    show_2(fds[(0) as usize]);
    {
        libcc2rs::unsafe_err::warnx(
            ((c"exit %c".as_ptr().cast_mut()).cast_const()),
            Box::<[VaArg]>::from([('x' as i32).into()]).iter(),
        );
        libcc2rs::cpp2rust_exit((0));
    };
    0
}
pub unsafe fn warnx_pointer_3(mut arg0: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut list: *const VaArg = ::std::ptr::null();
    list = __args.as_ptr();
    libcc2rs::unsafe_err::warnx((arg0), (list));
    return;
}
pub unsafe fn warn_pointer_4(mut arg0: *const libc::c_char, __args: Box<[VaArg]>) {
    let mut list: *const VaArg = ::std::ptr::null();
    list = __args.as_ptr();
    libcc2rs::unsafe_err::warn((arg0), (list));
    return;
}
pub unsafe fn __cpp2rust_init_globals() {}
