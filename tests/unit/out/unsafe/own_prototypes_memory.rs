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
    let mut p: *mut i32 = (c_malloc(
        (((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64) as usize),
    ) as *mut i32);
    let mut q: *mut i32 = (c_calloc(
        (3_usize as usize),
        ((::std::mem::size_of::<i32>() as u64) as usize),
    ) as *mut i32);
    {
        {
            (*p.offset((0) as isize)) = 1;
            (*p.offset((1) as isize)) = 2
        };
        (*p.offset((2) as isize)) = 3
    };
    {
        let mut __tmp_0 = { (q as *mut ::libc::c_void) };
        let mut __tmp_1 = { (p as *const ::libc::c_void) };
        if (((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64) as usize) != 0
        {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (((3_usize).wrapping_mul((::std::mem::size_of::<i32>() as usize)) as u64) as usize),
            )
        }
        (__tmp_0)
    };
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*q.offset((0) as isize)),
        (*q.offset((1) as isize)),
        (*q.offset((2) as isize)),
    );
    c_free((p as *mut ::libc::c_void));
    c_free((q as *mut ::libc::c_void));
    let mut a: libc::sockaddr_un = ({
        let mut __record: libc::sockaddr_un = std::mem::zeroed();
        __record.sun_family = (1 as libc::sa_family_t);
        __record.sun_path = std::mem::transmute(*b"/tmp/x\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
        __record
    });
    let mut b: libc::sockaddr_un = ({
        let mut __record: libc::sockaddr_un = std::mem::zeroed();
        __record.sun_path = [
            (('a' as i32) as libc::c_char),
            (('b' as i32) as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
            (0 as libc::c_char),
        ];
        __record
    });
    let mut in_: ::libc::sockaddr_in = ({
        let mut __record: ::libc::sockaddr_in = std::mem::zeroed();
        __record.sin_zero = [1_u8, 2_u8, 3_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8];
        __record
    });
    libc::printf(
        (c"%s %s %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (a.sun_path.as_mut_ptr()),
        (b.sun_path.as_mut_ptr()),
        (in_.sin_zero[(2) as usize] as i32),
        (in_.sin_zero[(3) as usize] as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
