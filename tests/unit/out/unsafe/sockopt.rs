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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: i32 = libc::socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    assert!(((s) >= (0)));
    let mut on: i32 = 1;
    assert!(
        ((libc::setsockopt(
            (s),
            (libc::SOL_SOCKET),
            (libc::SO_KEEPALIVE),
            ((&mut on as *mut i32) as *const ::libc::c_void),
            (::std::mem::size_of::<i32>() as libc::socklen_t)
        )) == (0))
    );
    assert!(
        ((libc::setsockopt(
            (s),
            (libc::IPPROTO_TCP),
            (libc::TCP_NODELAY),
            ((&mut on as *mut i32) as *const ::libc::c_void),
            (::std::mem::size_of::<i32>() as libc::socklen_t)
        )) == (0))
    );
    let mut err: i32 = -1_i32;
    let mut len: libc::socklen_t = (::std::mem::size_of::<i32>() as libc::socklen_t);
    assert!(
        ((libc::getsockopt(
            (s),
            (libc::SOL_SOCKET),
            (libc::SO_ERROR),
            ((&mut err as *mut i32) as *mut ::libc::c_void),
            (&mut len as *mut libc::socklen_t)
        )) == (0))
    );
    assert!(((err) == (0)));
    assert!(((libc::close((s))) == (0)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
