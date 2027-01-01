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
pub unsafe fn __cmsg_nxthdr_0(mut message: *mut msghdr, mut cmsg: *mut cmsghdr) -> *mut cmsghdr {
    if (((*cmsg).cmsg_len) < (::std::mem::size_of::<cmsghdr>())) {
        return std::ptr::null_mut();
    }
    let mut end: *mut u8 =
        ((*message).msg_control as *mut u8).offset(((*message).msg_controllen) as isize);
    let mut rest: usize = ((((end as usize)
        .wrapping_sub((cmsg as *mut u8) as usize)
        .cast_signed()
        / ::std::mem::size_of::<u8>().cast_signed()) as i64) as usize);
    let mut size: usize = (((((((*cmsg).cmsg_len) as u64)
        .wrapping_add((::std::mem::size_of::<usize>() as u64)))
    .wrapping_sub(1_u64))
        & ((!((::std::mem::size_of::<usize>() as usize).wrapping_sub(1_usize)) as usize) as u64))
        as usize);
    if ((rest) < ((size as u64).wrapping_add((::std::mem::size_of::<cmsghdr>() as u64)) as usize)) {
        return std::ptr::null_mut();
    }
    return (((cmsg as *mut u8).offset((size) as isize)) as *mut cmsghdr);
}
pub unsafe fn sendmsg_1(mut fd: i32, mut message: *const msghdr, mut flags: i32) -> isize {
    return libcc2rs::unsafe_message::sendmsg(
        (fd),
        (((*message).msg_name), ((*message).msg_namelen)),
        ((((*message).msg_iov).cast_const()), ((*message).msg_iovlen)),
        (((*message).msg_control), ((*message).msg_controllen)),
        (flags),
    );
}
pub unsafe fn recvmsg_2(mut fd: i32, mut message: *mut msghdr, mut flags: i32) -> isize {
    let mut name_size: libc::socklen_t = (*message).msg_namelen;
    let mut control_size: usize = (*message).msg_controllen;
    let mut result: isize = libcc2rs::unsafe_message::recvmsg(
        (fd),
        (
            ((*message).msg_name),
            (&mut name_size as *mut libc::socklen_t),
        ),
        ((((*message).msg_iov).cast_const()), ((*message).msg_iovlen)),
        (((*message).msg_control), (&mut control_size as *mut usize)),
        (&mut flags as *mut i32),
    );
    if ((result) >= (0_isize)) {
        (*message).msg_namelen = name_size;
        (*message).msg_controllen = control_size;
        (*message).msg_flags = flags;
    }
    return result;
}
pub unsafe fn sendmmsg_3(
    mut fd: i32,
    mut messages: *mut mmsghdr,
    mut count: u32,
    mut flags: i32,
) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut size: isize = sendmsg_1(
                    fd,
                    (&mut (*messages.offset((i) as isize)).msg_hdr as *mut msghdr).cast_const(),
                    flags,
                );
                if ((size) < (0_isize)) {
                    return if (i != 0) { (i as i32) } else { -1_i32 };
                }
                (*messages.offset((i) as isize)).msg_len = (size as u32);
            }
            i.prefix_inc();
        }
    }
    return (count as i32);
}
pub unsafe fn recvmmsg_4(
    mut fd: i32,
    mut messages: *mut mmsghdr,
    mut count: u32,
    mut flags: i32,
    mut time: *mut ::libc::timespec,
) -> i32 {
    let mut first: i32 = ((flags) & (!(65536_i32)));
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut size: isize = ({
                    let _message: *mut msghdr =
                        (&mut (*messages.offset((i) as isize)).msg_hdr as *mut msghdr);
                    let _flags: i32 = if ((i != 0) && ((first) != (flags))) {
                        ((first) | (64_i32))
                    } else {
                        first
                    };
                    recvmsg_2(fd, _message, _flags)
                });
                if ((size) < (0_isize)) {
                    return if (i != 0) { (i as i32) } else { -1_i32 };
                }
                (*messages.offset((i) as isize)).msg_len = (size as u32);
            }
            i.prefix_inc();
        }
    }
    return (count as i32);
}
pub unsafe fn send_fd_5(mut s: i32, mut fd: i32) {
    let mut m: msghdr = msghdr {
        msg_name: std::ptr::null_mut(),
        msg_namelen: 0 as libc::socklen_t,
        msg_iov: std::ptr::null_mut(),
        msg_iovlen: 0_usize,
        msg_control: std::ptr::null_mut(),
        msg_controllen: 0_usize,
        msg_flags: 0_i32,
    };
    let mut c: libc::c_char = (('!' as i32) as libc::c_char);
    let mut v: ::libc::iovec = ({
        let mut __record: ::libc::iovec = std::mem::zeroed();
        __record.iov_base = ((&mut c as *mut libc::c_char) as *mut ::libc::c_void);
        __record.iov_len = 1_usize;
        __record
    });
    let mut u: anon_6 = <anon_6>::default();
    {
        let mut __tmp_0 = { ((&mut u as *mut anon_6) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<anon_6>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    m.msg_iov = (&mut v as *mut ::libc::iovec);
    m.msg_iovlen = 1_usize;
    m.msg_control = (u.b.as_mut_ptr() as *mut ::libc::c_void);
    m.msg_controllen = ::std::mem::size_of::<[libc::c_char; 24]>();
    let mut h: *mut cmsghdr =
        (if (((*(&mut m as *mut msghdr)).msg_controllen) >= (::std::mem::size_of::<cmsghdr>())) {
            ((*(&mut m as *mut msghdr)).msg_control as *mut cmsghdr)
        } else {
            (0 as *mut cmsghdr)
        });
    (*h).cmsg_level = libc::SOL_SOCKET;
    (*h).cmsg_type = (1_i32);
    (*h).cmsg_len = (((((((((::std::mem::size_of::<cmsghdr>()) as usize)
        .wrapping_add((::std::mem::size_of::<usize>() as usize))
        as usize)
        .wrapping_sub(1_usize)) as u64)
        & ((!((::std::mem::size_of::<usize>() as usize).wrapping_sub(1_usize)) as usize) as u64))
        as u64)
        .wrapping_add(((::std::mem::size_of::<i32>()) as u64))) as usize);
    {
        let mut __tmp_1 = { ((((h).offset((1) as isize)) as *mut u8) as *mut ::libc::c_void) };
        let mut __tmp_2 = { ((&mut fd as *mut i32) as *const ::libc::c_void) };
        if (::std::mem::size_of::<i32>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_2), (__tmp_1), (::std::mem::size_of::<i32>()))
        }
        (__tmp_1)
    };
    let mut n: isize = sendmsg_1(s, (&mut m as *mut msghdr).cast_const(), 0);
    libc::printf(
        (c"%zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_6 {
    pub b: [libc::c_char; 24],
    pub a: cmsghdr,
}
pub unsafe fn receive_fd_7(mut s: i32) -> i32 {
    let mut m: msghdr = <msghdr>::default();
    {
        let mut __tmp_3 = { ((&mut m as *mut msghdr) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_3) as *mut u8;
        for offset in 0..(::std::mem::size_of::<msghdr>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_3)
    };
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    let mut v: ::libc::iovec = ({
        let mut __record: ::libc::iovec = std::mem::zeroed();
        __record.iov_base = (b.as_mut_ptr() as *mut ::libc::c_void);
        __record.iov_len = ::std::mem::size_of::<[libc::c_char; 8]>();
        __record
    });
    let mut control: [libc::c_char; 128] = [(0 as libc::c_char); 128];
    m.msg_iov = (&mut v as *mut ::libc::iovec);
    m.msg_iovlen = 1_usize;
    m.msg_control = (control.as_mut_ptr() as *mut ::libc::c_void);
    m.msg_controllen = ::std::mem::size_of::<[libc::c_char; 128]>();
    let mut n: isize = recvmsg_2(s, (&mut m as *mut msghdr), 0);
    libc::printf(
        (c"%zd %c %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (b[(0) as usize] as i32),
        (m.msg_controllen),
    );
    let mut fd: i32 = -1_i32;
    {
        let mut h: *mut cmsghdr = (if (((*(&mut m as *mut msghdr)).msg_controllen)
            >= (::std::mem::size_of::<cmsghdr>()))
        {
            ((*(&mut m as *mut msghdr)).msg_control as *mut cmsghdr)
        } else {
            (0 as *mut cmsghdr)
        });
        'loop_: while !(h).is_null() {
            'for_body: {
                if ((((*h).cmsg_level) == (libc::SOL_SOCKET)) && (((*h).cmsg_type) == (1_i32))) {
                    {
                        let mut __tmp_4 = { ((&mut fd as *mut i32) as *mut ::libc::c_void) };
                        let mut __tmp_5 =
                            { ((((h).offset((1) as isize)) as *mut u8) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_5),
                                (__tmp_4),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_4)
                    };
                }
            }
            h = __cmsg_nxthdr_0((&mut m as *mut msghdr), h);
        }
    }
    return fd;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: [i32; 2] = [0_i32; 2];
    let mut p: [i32; 2] = [0_i32; 2];
    libc::socketpair((1), (libc::SOCK_STREAM), (0), (s.as_mut_ptr()));
    libc::pipe((p.as_mut_ptr()));
    send_fd_5(s[(0) as usize], p[(1) as usize]);
    let mut fd: i32 = receive_fd_7(s[(1) as usize]);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((fd) != (p[(1) as usize])) && ((fd) >= (0))) as i32),
    );
    libc::close((p[(1) as usize]));
    libc::write(
        (fd),
        (c"sent".as_ptr().cast_mut() as *const ::libc::c_void),
        (4_usize),
    );
    libc::close((fd));
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    libc::read(
        (p[(0) as usize]),
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (8_usize),
    );
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
    );
    libc::close((s[(0) as usize]));
    libc::close((s[(1) as usize]));
    let mut d: i32 = libc::socket((1), (libc::SOCK_DGRAM), (0));
    let mut e: i32 = libc::socket((1), (libc::SOCK_DGRAM), (0));
    let mut a: libc::sockaddr_un = ({
        let mut __record: libc::sockaddr_un = std::mem::zeroed();
        __record.sun_family = (1 as libc::sa_family_t);
        __record.sun_path = std::mem::transmute(*b"/tmp/cpp2rust-msg-a\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
        __record
    });
    let mut c: libc::sockaddr_un = ({
        let mut __record: libc::sockaddr_un = std::mem::zeroed();
        __record.sun_family = (1 as libc::sa_family_t);
        __record.sun_path = std::mem::transmute(*b"/tmp/cpp2rust-msg-b\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
        __record
    });
    let mut from: libc::sockaddr_un = std::mem::zeroed();
    libc::unlink(((a.sun_path.as_mut_ptr()).cast_const()));
    libc::unlink(((c.sun_path.as_mut_ptr()).cast_const()));
    libc::bind(
        (d),
        (((&mut a as *mut libc::sockaddr_un) as *mut libc::sockaddr).cast_const()),
        (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t),
    );
    libc::bind(
        (e),
        (((&mut c as *mut libc::sockaddr_un) as *mut libc::sockaddr).cast_const()),
        (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t),
    );
    let mut v: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (c"scat".as_ptr().cast_mut() as *mut ::libc::c_void);
            __record.iov_len = 4_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (c"ter".as_ptr().cast_mut() as *mut ::libc::c_void);
            __record.iov_len = 3_usize;
            __record
        }),
    ];
    let mut m: msghdr = msghdr {
        msg_name: std::ptr::null_mut(),
        msg_namelen: 0 as libc::socklen_t,
        msg_iov: std::ptr::null_mut(),
        msg_iovlen: 0_usize,
        msg_control: std::ptr::null_mut(),
        msg_controllen: 0_usize,
        msg_flags: 0_i32,
    };
    m.msg_name = ((&mut c as *mut libc::sockaddr_un) as *mut ::libc::c_void);
    m.msg_namelen = (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t);
    m.msg_iov = v.as_mut_ptr();
    m.msg_iovlen = 2_usize;
    libc::printf(
        (c"%zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sendmsg_1(d, (&mut m as *mut msghdr).cast_const(), 0)),
    );
    let mut x: [libc::c_char; 3] = [(0 as libc::c_char); 3];
    let mut y: [libc::c_char; 3] = [(0 as libc::c_char); 3];
    let mut w: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (x.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (y.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 2_usize;
            __record
        }),
    ];
    m.msg_name = ((&mut from as *mut libc::sockaddr_un) as *mut ::libc::c_void);
    m.msg_namelen = (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t);
    m.msg_iov = w.as_mut_ptr();
    let mut n: isize = recvmsg_2(e, (&mut m as *mut msghdr), 0);
    libc::printf(
        (c"%zd %.3s %.2s %d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (x.as_mut_ptr()),
        (y.as_mut_ptr()),
        ((((m.msg_flags) & (32_i32)) != (0)) as i32),
        (from.sun_path.as_mut_ptr()),
    );
    let mut mm: [mmsghdr; 2] = [<mmsghdr>::default(); 2];
    {
        let mut __tmp_6 = { (mm.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_6) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[mmsghdr; 2]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_6)
    };
    let mut o: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (c"one".as_ptr().cast_mut() as *mut ::libc::c_void);
            __record.iov_len = 3_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (c"four".as_ptr().cast_mut() as *mut ::libc::c_void);
            __record.iov_len = 4_usize;
            __record
        }),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                mm[(i) as usize].msg_hdr.msg_name =
                    ((&mut c as *mut libc::sockaddr_un) as *mut ::libc::c_void);
                mm[(i) as usize].msg_hdr.msg_namelen =
                    (::std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t);
                mm[(i) as usize].msg_hdr.msg_iov =
                    (o.as_mut_ptr().offset((i) as isize) as *mut ::libc::iovec);
                mm[(i) as usize].msg_hdr.msg_iovlen = 1_usize;
            }
            i.prefix_inc();
        }
    }
    let mut r: i32 = sendmmsg_3(d, mm.as_mut_ptr(), 2_u32, 0);
    libc::printf(
        (c"%d %u %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (mm[(0) as usize].msg_len),
        (mm[(1) as usize].msg_len),
    );
    let mut q: [[libc::c_char; 8]; 2] = [[(0 as libc::c_char); 8], [0; 8]];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                mm[(i) as usize].msg_hdr.msg_name = (0 as *mut ::libc::c_void);
                mm[(i) as usize].msg_hdr.msg_namelen = (0 as libc::socklen_t);
                o[(i) as usize].iov_base = ((q.as_mut_ptr().offset((i) as isize)
                    as *mut libc::c_char)
                    as *mut ::libc::c_void);
                o[(i) as usize].iov_len = 8_usize;
            }
            i.prefix_inc();
        }
    }
    r = recvmmsg_4(e, mm.as_mut_ptr(), 2_u32, 0, std::ptr::null_mut());
    libc::printf(
        (c"%d %u %u %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (mm[(0) as usize].msg_len),
        (mm[(1) as usize].msg_len),
        (q[(0) as usize].as_mut_ptr()),
        (q[(1) as usize].as_mut_ptr()),
    );
    m.msg_iov = w.as_mut_ptr();
    r = (recvmsg_2(e, (&mut m as *mut msghdr), (64_i32)) as i32);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EAGAIN)) as i32),
    );
    libc::close((d));
    libc::close((e));
    libc::unlink(((a.sun_path.as_mut_ptr()).cast_const()));
    libc::unlink(((c.sun_path.as_mut_ptr()).cast_const()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
