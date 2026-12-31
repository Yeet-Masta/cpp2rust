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
pub struct msghdr {
    pub msg_name: *mut ::libc::c_void,
    pub msg_namelen: libc::socklen_t,
    pub msg_iov: *mut ::libc::iovec,
    pub msg_iovlen: usize,
    pub msg_control: *mut ::libc::c_void,
    pub msg_controllen: usize,
    pub msg_flags: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cmsghdr {
    pub cmsg_len: usize,
    pub cmsg_level: i32,
    pub cmsg_type: i32,
    pub __cmsg_data: [u8; 0],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct mmsghdr {
    pub msg_hdr: msghdr,
    pub msg_len: u32,
}
pub static mut do_bind_0: std::cell::LazyCell<
    Option<unsafe fn(i32, *const libc::sockaddr, libc::socklen_t) -> i32>,
> = std::cell::LazyCell::new(|| unsafe {
    (Some(bind_pointer_1 as unsafe fn(i32, *const libc::sockaddr, libc::socklen_t) -> i32)
        as Option<unsafe fn(i32, *const libc::sockaddr, libc::socklen_t) -> i32>)
});
pub static mut do_connect_2: std::cell::LazyCell<
    Option<unsafe fn(i32, *const libc::sockaddr, libc::socklen_t) -> i32>,
> = std::cell::LazyCell::new(|| unsafe {
    (Some(connect_pointer_3 as unsafe fn(i32, *const libc::sockaddr, libc::socklen_t) -> i32)
        as Option<unsafe fn(i32, *const libc::sockaddr, libc::socklen_t) -> i32>)
});
pub static mut do_name_4: std::cell::LazyCell<
    Option<unsafe fn(i32, *mut libc::sockaddr, *mut libc::socklen_t) -> i32>,
> = std::cell::LazyCell::new(|| unsafe {
    (Some(getsockname_pointer_5 as unsafe fn(i32, *mut libc::sockaddr, *mut libc::socklen_t) -> i32)
        as Option<unsafe fn(i32, *mut libc::sockaddr, *mut libc::socklen_t) -> i32>)
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: libc::sockaddr_un = std::mem::zeroed();
    {
        let mut __tmp_0 = { ((&mut a as *mut libc::sockaddr_un) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<libc::sockaddr_un>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    a.sun_family = (1 as libc::sa_family_t);
    libc::strcpy(
        (a.sun_path.as_mut_ptr()),
        ((c"/tmp/cpp2rust-pointers.sock".as_ptr().cast_mut()).cast_const()),
    );
    libc::unlink(((a.sun_path.as_mut_ptr()).cast_const()));
    let mut s: i32 = libc::socket((1), (libc::SOCK_STREAM), (0));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let _arg1: *const libc::sockaddr =
                ((&mut a as *mut libc::sockaddr_un) as *mut libc::sockaddr).cast_const();
            let _arg2: libc::socklen_t =
                (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut do_bind_0)).unwrap()(s, _arg1, _arg2)
        }),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::listen((s), (1))),
    );
    let mut c: i32 = libc::socket((1), (libc::SOCK_STREAM), (0));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ({
            let _arg1: *const libc::sockaddr =
                ((&mut a as *mut libc::sockaddr_un) as *mut libc::sockaddr).cast_const();
            let _arg2: libc::socklen_t =
                (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut do_connect_2)).unwrap()(c, _arg1, _arg2)
        }),
    );
    let mut b: libc::sockaddr_un = std::mem::zeroed();
    let mut n: libc::socklen_t = (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut do_name_4)).unwrap()(
            s,
            ((&mut b as *mut libc::sockaddr_un) as *mut libc::sockaddr),
            (&mut n as *mut libc::socklen_t),
        )),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.sun_path.as_mut_ptr()),
    );
    libc::close((c));
    libc::close((s));
    libc::unlink(((a.sun_path.as_mut_ptr()).cast_const()));
    return 0;
}
pub unsafe fn bind_pointer_1(
    mut arg0: i32,
    mut arg1: *const libc::sockaddr,
    mut arg2: libc::socklen_t,
) -> i32 {
    return libc::bind((arg0), (arg1), (arg2));
}
pub unsafe fn connect_pointer_3(
    mut arg0: i32,
    mut arg1: *const libc::sockaddr,
    mut arg2: libc::socklen_t,
) -> i32 {
    return libc::connect((arg0), (arg1), (arg2));
}
pub unsafe fn getsockname_pointer_5(
    mut arg0: i32,
    mut arg1: *mut libc::sockaddr,
    mut arg2: *mut libc::socklen_t,
) -> i32 {
    return libc::getsockname((arg0), (arg1), (arg2));
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const do_bind_0);
    std::cell::LazyCell::force(&*&raw const do_connect_2);
    std::cell::LazyCell::force(&*&raw const do_name_4);
}
