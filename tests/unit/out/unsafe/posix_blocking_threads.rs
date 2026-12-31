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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union epoll_data {
    pub ptr: *mut ::libc::c_void,
    pub fd: i32,
    pub u32: u32,
    pub u64: u64,
}
#[repr(C, packed(1))]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct epoll_event {
    pub events: u32,
    pub data: epoll_data,
}
pub static mut fds_0: libcc2rs::LazyStatic<[i32; 2]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0_i32; 2] });
pub unsafe fn write_later_1(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::usleep((20000_u32));
    libc::write(
        ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(1) as usize]),
        ((arg).cast_const()),
        (libc::strlen((arg as *const libc::c_char))),
    );
    return (0 as *mut ::libc::c_void);
}
pub unsafe fn with_writer_2(mut f: Option<unsafe fn()>, mut text: *const libc::c_char) {
    let mut t: u64 = 0_u64;
    libc::pipe(((*libcc2rs::LazyStatic::get(&raw mut fds_0)).as_mut_ptr()));
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(write_later_1 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (text as *mut ::libc::c_void),
    );
    (f).unwrap()();
    libc::pthread_join((t), (std::ptr::null_mut()));
    libc::close(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]));
    libc::close(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(1) as usize]));
}
pub unsafe fn use_read_3() {
    let mut b: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut n: isize = libc::read(
        ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]),
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (::std::mem::size_of::<[libc::c_char; 16]>()),
    );
    libc::printf(
        (c"read %zd %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (b.as_mut_ptr()),
    );
}
pub unsafe fn use_poll_4() {
    let mut p: ::libc::pollfd = ({
        let mut __record: ::libc::pollfd = std::mem::zeroed();
        __record.fd = (*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize];
        __record.events = 1_i16;
        __record
    });
    let mut n: i32 = libc::poll(
        (&mut p as *mut ::libc::pollfd),
        (1 as ::libc::nfds_t),
        (5000),
    );
    libc::printf(
        (c"poll %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (((p.revents as i32) == (1)) as i32),
    );
}
pub unsafe fn use_select_5() {
    let mut s: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    libc::FD_ZERO((&mut s as *mut ::libc::fd_set));
    libc::FD_SET(
        ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]),
        (&mut s as *mut ::libc::fd_set),
    );
    let mut t: ::libc::timeval = ({
        let mut __record: ::libc::timeval = std::mem::zeroed();
        __record.tv_sec = (5 as ::libc::time_t);
        __record
    });
    let mut n: i32 = libc::select(
        (((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]) + (1)),
        (&mut s as *mut ::libc::fd_set),
        (std::ptr::null_mut()),
        (std::ptr::null_mut()),
        (&mut t as *mut ::libc::timeval),
    );
    libc::printf(
        (c"select %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (((libc::FD_ISSET(
            ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]),
            ((&mut s as *mut ::libc::fd_set).cast_const()),
        ) as i32)
            != (0)) as i32),
    );
}
pub unsafe fn use_epoll_6() {
    let mut e: i32 = libc::epoll_create1(0 as i32);
    let mut ev: epoll_event = epoll_event {
        events: (1_u32),
        data: epoll_data {
            fd: (*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize],
        },
    };
    let mut out: epoll_event = <epoll_event>::default();
    epoll_ctl_foreign(
        e,
        1,
        (*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize],
        (&mut ev as *mut epoll_event),
    );
    let mut n: i32 = epoll_wait_foreign(e, (&mut out as *mut epoll_event), 1, 5000);
    libc::printf(
        (c"epoll %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (((out.data.fd) == ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize])) as i32),
    );
    libc::close((e));
}
pub unsafe fn use_stream_7() {
    let mut f: *mut ::libc::FILE = libc::fdopen(
        (libc::dup(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]))),
        ((c"r".as_ptr().cast_mut()).cast_const()),
    );
    let mut b: [libc::c_char; 16] = [(0 as libc::c_char); 16];
    let mut s: *mut libc::c_char = libc::fgets(
        (b.as_mut_ptr()),
        (::std::mem::size_of::<[libc::c_char; 16]>() as i32),
        (f),
    );
    libc::printf(
        (c"fgets %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (s),
    );
    libc::fclose((f));
}
pub unsafe fn use_readv_8() {
    let mut a: [libc::c_char; 2] = [(0 as libc::c_char); 2];
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    let mut v: [::libc::iovec; 2] = [
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (a.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 2_usize;
            __record
        }),
        ({
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = (b.as_mut_ptr() as *mut ::libc::c_void);
            __record.iov_len = 7_usize;
            __record
        }),
    ];
    let mut n: isize = libc::readv(
        (*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize] as i32,
        (v.as_mut_ptr()).cast_const() as *const ::libc::iovec,
        2 as i32,
    );
    libc::printf(
        (c"readv %zd %.2s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (a.as_mut_ptr()),
        (b.as_mut_ptr()),
    );
}
pub static mut port_9: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn client_10(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::usleep((20000_u32));
    let mut s: i32 = libc::socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    let mut a: ::libc::sockaddr_in = std::mem::zeroed();
    a.sin_family = (2 as libc::sa_family_t);
    a.sin_port = ((*libcc2rs::LazyStatic::get(&raw mut port_9)) as ::libc::in_port_t);
    a.sin_addr.s_addr =
        ((u32::to_be(((2130706433 as ::libc::in_addr_t) as u32))) as ::libc::in_addr_t);
    libc::connect(
        (s),
        (((&mut a as *mut ::libc::sockaddr_in) as *mut libc::sockaddr).cast_const()),
        (::std::mem::size_of::<::libc::sockaddr_in>() as libc::socklen_t),
    );
    libc::usleep((20000_u32));
    libc::send(
        (s),
        (c"ping".as_ptr().cast_mut() as *const ::libc::c_void),
        (4_usize),
        (0),
    );
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    libc::recv(
        (s),
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (::std::mem::size_of::<[libc::c_char; 8]>()),
        (0),
    );
    libc::printf(
        (c"client %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
    );
    libc::close((s));
    return (0 as *mut ::libc::c_void);
}
pub unsafe fn sockets_11() {
    let mut s: i32 = libc::socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    let mut a: ::libc::sockaddr_in = std::mem::zeroed();
    a.sin_family = (2 as libc::sa_family_t);
    a.sin_addr.s_addr =
        ((u32::to_be(((2130706433 as ::libc::in_addr_t) as u32))) as ::libc::in_addr_t);
    libc::bind(
        (s),
        (((&mut a as *mut ::libc::sockaddr_in) as *mut libc::sockaddr).cast_const()),
        (::std::mem::size_of::<::libc::sockaddr_in>() as libc::socklen_t),
    );
    libc::listen((s), (1));
    let mut n: libc::socklen_t = (::std::mem::size_of::<::libc::sockaddr_in>() as libc::socklen_t);
    libc::getsockname(
        (s),
        ((&mut a as *mut ::libc::sockaddr_in) as *mut libc::sockaddr),
        (&mut n as *mut libc::socklen_t),
    );
    (*libcc2rs::LazyStatic::get(&raw mut port_9)) = (a.sin_port as i32);
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(client_10 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    let mut c: i32 = libc::accept(
        (s),
        ((0 as *mut ::libc::c_void) as *mut libc::sockaddr),
        (std::ptr::null_mut()),
    );
    let mut b: [libc::c_char; 8] = [(0 as libc::c_char); 8];
    libc::recv(
        (c),
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (::std::mem::size_of::<[libc::c_char; 8]>()),
        (0),
    );
    libc::printf(
        (c"server %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (b.as_mut_ptr()),
    );
    libc::usleep((20000_u32));
    libc::send(
        (c),
        (c"pong".as_ptr().cast_mut() as *const ::libc::c_void),
        (4_usize),
        (0),
    );
    libc::pthread_join((t), (std::ptr::null_mut()));
    libc::close((c));
    libc::close((s));
}
pub unsafe fn read_all_12(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut total: i64 = 0_i64;
    let mut n: isize = 0_isize;
    'loop_: while (({
        n = libc::read(
            ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]),
            ((*libcc2rs::LazyStatic::get(&raw mut b_13)).as_mut_ptr() as *mut ::libc::c_void),
            (::std::mem::size_of::<[libc::c_char; 4096]>()),
        );
        n
    }) > (0_isize))
    {
        total += (n as i64);
    }
    (*(arg as *mut i64)) = total;
    return (0 as *mut ::libc::c_void);
}
static mut b_13: libcc2rs::LazyStatic<[libc::c_char; 4096]> =
    libcc2rs::LazyStatic::new(|| unsafe { [(0 as libc::c_char); 4096] });
pub unsafe fn big_write_14() {
    let mut t: u64 = 0_u64;
    let mut total: i64 = 0_i64;
    libc::pipe(((*libcc2rs::LazyStatic::get(&raw mut fds_0)).as_mut_ptr()));
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(read_all_12 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        ((&mut total as *mut i64) as *mut ::libc::c_void),
    );
    let mut big: *mut libc::c_char = (c_calloc((1_usize), (1000000_usize)) as *mut libc::c_char);
    let mut n: isize = libc::write(
        ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(1) as usize]),
        (big as *const ::libc::c_void),
        (1000000_usize),
    );
    libc::close(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(1) as usize]));
    libc::pthread_join((t), (std::ptr::null_mut()));
    libc::printf(
        (c"write %zd %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (total),
    );
    libc::close(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]));
    c_free((big as *mut ::libc::c_void));
}
pub unsafe fn tell_child_15(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::usleep((20000_u32));
    libc::write(
        (*(arg as *mut i32)),
        (c"x".as_ptr().cast_mut() as *const ::libc::c_void),
        (1_usize),
    );
    return (0 as *mut ::libc::c_void);
}
pub unsafe fn wait_child_16() {
    libc::pipe(((*libcc2rs::LazyStatic::get(&raw mut fds_0)).as_mut_ptr()));
    let mut p: i32 = fork_foreign();
    if ((p) == (0)) {
        let mut c: libc::c_char = (0 as libc::c_char);
        libc::read(
            ((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]),
            ((&mut c as *mut libc::c_char) as *mut ::libc::c_void),
            (1_usize),
        );
        libcc2rs::cpp2rust_quick_exit((5));
    }
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(tell_child_15 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        ((&mut (*libcc2rs::LazyStatic::get(&raw mut fds_0))[(1) as usize] as *mut i32)
            as *mut ::libc::c_void),
    );
    let mut status: i32 = 0_i32;
    libc::waitpid(p as i32, (&mut status as *mut i32) as *mut i32, 0 as i32);
    libc::pthread_join((t), (std::ptr::null_mut()));
    libc::printf(
        (c"child %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((status) & (65280)) >> (8)),
    );
    libc::close(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(0) as usize]));
    libc::close(((*libcc2rs::LazyStatic::get(&raw mut fds_0))[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::setvbuf((c_stdout()), (std::ptr::null_mut()), (1), (0_usize));
    with_writer_2(
        Some(use_read_3 as unsafe fn()),
        (c"abc".as_ptr().cast_mut()).cast_const(),
    );
    with_writer_2(
        Some(use_poll_4 as unsafe fn()),
        (c"abc".as_ptr().cast_mut()).cast_const(),
    );
    with_writer_2(
        Some(use_select_5 as unsafe fn()),
        (c"abc".as_ptr().cast_mut()).cast_const(),
    );
    with_writer_2(
        Some(use_epoll_6 as unsafe fn()),
        (c"abc".as_ptr().cast_mut()).cast_const(),
    );
    with_writer_2(
        Some(use_stream_7 as unsafe fn()),
        (c"line\n".as_ptr().cast_mut()).cast_const(),
    );
    with_writer_2(
        Some(use_readv_8 as unsafe fn()),
        (c"abcdef".as_ptr().cast_mut()).cast_const(),
    );
    sockets_11();
    big_write_14();
    wait_child_16();
    return 0;
}
::libcc2rs::foreign_function_unsafe!(epoll_ctl_foreign = epoll_ctl(a0: i32 , a1: i32 , a2: i32 , a3: *mut epoll_event , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(epoll_wait_foreign = epoll_wait(a0: i32 , a1: *mut epoll_event , a2: i32 , a3: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut fds_0);
    libcc2rs::LazyStatic::get(&raw mut port_9);
}
