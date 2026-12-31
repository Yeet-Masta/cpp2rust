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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct rlimit {
    pub rlim_cur: u64,
    pub rlim_max: u64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub ru_maxrss: i64,
    pub __ru_maxrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_1 {
    pub ru_ixrss: i64,
    pub __ru_ixrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_2 {
    pub ru_idrss: i64,
    pub __ru_idrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_3 {
    pub ru_isrss: i64,
    pub __ru_isrss_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_4 {
    pub ru_minflt: i64,
    pub __ru_minflt_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_5 {
    pub ru_majflt: i64,
    pub __ru_majflt_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_6 {
    pub ru_nswap: i64,
    pub __ru_nswap_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_7 {
    pub ru_inblock: i64,
    pub __ru_inblock_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_8 {
    pub ru_oublock: i64,
    pub __ru_oublock_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_9 {
    pub ru_msgsnd: i64,
    pub __ru_msgsnd_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_10 {
    pub ru_msgrcv: i64,
    pub __ru_msgrcv_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_11 {
    pub ru_nsignals: i64,
    pub __ru_nsignals_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_12 {
    pub ru_nvcsw: i64,
    pub __ru_nvcsw_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_13 {
    pub ru_nivcsw: i64,
    pub __ru_nivcsw_word: i64,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct rusage {
    pub ru_utime: ::libc::timeval,
    pub ru_stime: ::libc::timeval,
    pub anon_0: anon_0,
    pub anon_1: anon_1,
    pub anon_2: anon_2,
    pub anon_3: anon_3,
    pub anon_4: anon_4,
    pub anon_5: anon_5,
    pub anon_6: anon_6,
    pub anon_7: anon_7,
    pub anon_8: anon_8,
    pub anon_9: anon_9,
    pub anon_10: anon_10,
    pub anon_11: anon_11,
    pub anon_12: anon_12,
    pub anon_13: anon_13,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sysinfo {
    pub uptime: i64,
    pub loads: [u64; 3],
    pub totalram: u64,
    pub freeram: u64,
    pub sharedram: u64,
    pub bufferram: u64,
    pub totalswap: u64,
    pub freeswap: u64,
    pub procs: u16,
    pub pad: u16,
    pub totalhigh: u64,
    pub freehigh: u64,
    pub mem_unit: u32,
    pub _f: [libc::c_char; 0],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerval {
    pub it_interval: ::libc::timeval,
    pub it_value: ::libc::timeval,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
pub unsafe fn seconds_14(mut t: ::libc::timeval) -> f64 {
    return ((t.tv_sec as f64) + ((t.tv_usec as f64) / (1e+06_f64)));
}
pub unsafe fn usage_15() -> rusage {
    let mut u: rusage = <rusage>::default();
    {
        let mut __tmp_0 = { ((&mut u as *mut rusage) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<rusage>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    if (getrusage_foreign((0_i32), (&mut u as *mut rusage)) != 0) {
        libc::perror(((c"getrusage".as_ptr().cast_mut()).cast_const()));
    }
    return u;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut u: rusage = usage_15();
    libc::printf(
        (c"%d %d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((u.anon_0.ru_maxrss) > (0_i64)) as i32),
        (((seconds_14(u.ru_utime)) >= (0_f64)) as i32),
        (::std::mem::size_of::<rusage>()),
    );
    let mut h: *mut rusage = (c_malloc((::std::mem::size_of::<rusage>())) as *mut rusage);
    (*h) = u;
    (*h).anon_0.ru_maxrss = 5_i64;
    libc::printf(
        (c"%ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*h).anon_0.ru_maxrss),
        (((u.anon_0.ru_maxrss) != (5_i64)) as i32),
    );
    c_free((h as *mut ::libc::c_void));
    let mut l: rlimit = rlimit {
        rlim_cur: 0_u64,
        rlim_max: 0_u64,
    };
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getrlimit_foreign((7_u32), (&mut l as *mut rlimit))),
        (((l.rlim_cur) > (0_u64)) as i32),
    );
    let mut t: itimerval = itimerval {
        it_interval: std::mem::zeroed(),
        it_value: ({
            let mut __record: ::libc::timeval = std::mem::zeroed();
            __record.tv_sec = (100 as ::libc::time_t);
            __record
        }),
    };
    let mut old: itimerval = <itimerval>::default();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (setitimer_foreign(
            (0_u32),
            (&mut t as *mut itimerval).cast_const(),
            std::ptr::null_mut(),
        )),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (getitimer_foreign((0_u32), (&mut old as *mut itimerval))),
        (((old.it_value.tv_sec) > (90 as ::libc::time_t)) as i32),
    );
    {
        let mut __tmp_1 = { ((&mut t as *mut itimerval) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_1) as *mut u8;
        for offset in 0..(::std::mem::size_of::<itimerval>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_1)
    };
    setitimer_foreign(
        (0_u32),
        (&mut t as *mut itimerval).cast_const(),
        (&mut old as *mut itimerval),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old.it_value.tv_sec) > (90 as ::libc::time_t)) as i32),
    );
    let mut si: sysinfo = <sysinfo>::default();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sysinfo_foreign((&mut si as *mut sysinfo))),
        (((si.uptime) > (0_i64)) as i32),
    );
    let mut sv: ::libc::statvfs = std::mem::zeroed();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::statvfs(
            ((c"/".as_ptr().cast_mut()).cast_const()),
            (&mut sv as *mut ::libc::statvfs),
        )),
        (((sv.f_bsize) > (0_u64)) as i32),
    );
    let mut fd: i32 = libc::timerfd_create(libc::CLOCK_MONOTONIC as i32, 0 as i32);
    let mut it: itimerspec = itimerspec {
        it_interval: std::mem::zeroed(),
        it_value: ({
            let mut __record: ::libc::timespec = std::mem::zeroed();
            __record.tv_nsec = 1000_i64;
            __record
        }),
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (timerfd_settime_foreign(
            fd,
            0,
            (&mut it as *mut itimerspec).cast_const(),
            std::ptr::null_mut(),
        )),
    );
    let mut n: u64 = 0_u64;
    libc::printf(
        (c"%zd %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::read(
            (fd),
            ((&mut n as *mut u64) as *mut ::libc::c_void),
            (8_usize),
        )),
        (n as i32),
    );
    let mut ep: i32 = libc::epoll_create1(0 as i32);
    let mut ev: epoll_event = epoll_event {
        events: (1_u32),
        data: epoll_data { fd: 42 },
    };
    let mut p: [i32; 2] = [0_i32; 2];
    if (libc::pipe((p.as_mut_ptr())) != 0) {
        return 1;
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (epoll_ctl_foreign(ep, 1, p[(0) as usize], (&mut ev as *mut epoll_event))),
    );
    if ((libc::write(
        (p[(1) as usize]),
        (c"x".as_ptr().cast_mut() as *const ::libc::c_void),
        (1_usize),
    )) != (1_isize))
    {
        return 1;
    }
    let mut got: [epoll_event; 4] = [<epoll_event>::default(); 4];
    let mut k: i32 = epoll_wait_foreign(ep, got.as_mut_ptr(), 4, 1000);
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (k),
        (got[(0) as usize].data.fd),
        (((got[(0) as usize].events) == (1_u32)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (epoll_ctl_foreign(ep, 2, p[(0) as usize], std::ptr::null_mut())),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (epoll_ctl_foreign(ep, 2, p[(0) as usize], std::ptr::null_mut())),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOENT)) as i32),
    );
    libc::close((fd));
    libc::close((ep));
    libc::close((p[(0) as usize]));
    libc::close((p[(1) as usize]));
    return 0;
}
::libcc2rs::foreign_function_unsafe!(getrusage_foreign = getrusage(a0: i32 , a1: *mut rusage , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getrlimit_foreign = getrlimit(a0: u32 , a1: *mut rlimit , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setitimer_foreign = setitimer(a0: u32 , a1: *const itimerval , a2: *mut itimerval , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(getitimer_foreign = getitimer(a0: u32 , a1: *mut itimerval , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(sysinfo_foreign = sysinfo(a0: *mut sysinfo , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(timerfd_settime_foreign = timerfd_settime(a0: i32 , a1: i32 , a2: *const itimerspec , a3: *mut itimerspec , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(epoll_ctl_foreign = epoll_ctl(a0: i32 , a1: i32 , a2: i32 , a3: *mut epoll_event , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(epoll_wait_foreign = epoll_wait(a0: i32 , a1: *mut epoll_event , a2: i32 , a3: i32 , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {}
