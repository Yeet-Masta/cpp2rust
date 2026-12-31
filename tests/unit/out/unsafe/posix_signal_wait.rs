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
pub struct __sigset_t_struct {
    pub __val: [u64; 16],
}
pub unsafe fn ppoll_0(
    mut fds: *mut ::libc::pollfd,
    mut count: ::libc::nfds_t,
    mut time: *const ::libc::timespec,
    mut set: *const __sigset_t_struct,
) -> i32 {
    return libcc2rs::unsafe_signal::ppoll(
        (fds),
        (count),
        (time),
        (((!((set).is_null())) as i32) != 0).then_some(
            (if !(set).is_null() {
                (*set).__val[(0) as usize]
            } else {
                0_u64
            }),
        ),
    );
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
pub struct anon_1 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_1,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct siginfo_t_struct {
    pub si_signo: i32,
    pub si_errno: i32,
    pub si_code: i32,
    pub si_pid: i32,
    pub si_uid: ::libc::uid_t,
    pub si_status: i32,
    pub si_addr: *mut ::libc::c_void,
    pub si_value: sigval,
    pub si_band: i64,
    pub si_fd: i32,
    pub si_timerid: i32,
    pub si_overrun: i32,
    pub __pad: [i32; 17],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_2 {
    pub sa_handler: Option<unsafe fn(i32)>,
    pub sa_sigaction: Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sigaction {
    pub __sigaction_handler: anon_2,
    pub sa_mask: __sigset_t_struct,
    pub sa_flags: i32,
    pub sa_restorer: Option<unsafe fn()>,
}
pub static mut __cpp2rust_actions_3: libcc2rs::LazyStatic<
    [Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>; 65],
> = libcc2rs::LazyStatic::new(|| unsafe { [None; 65] });
pub unsafe fn __cpp2rust_set_info_4(
    mut info: *mut siginfo_t_struct,
    mut sig: i32,
    mut code: i32,
    mut error: i32,
    mut pid: i32,
    mut uid: u32,
    mut status: i32,
    mut band: i64,
    mut fd: i32,
    mut value: u64,
) {
    (*info) = <siginfo_t_struct>::default();
    (*info).si_signo = sig;
    (*info).si_code = code;
    (*info).si_errno = error;
    if (((code) > (0)) && ((sig) == (29))) {
        (*info).si_band = band;
        (*info).si_fd = fd;
    } else if (((code) > (0))
        && (((sig) == (4))
            || ((sig) == (8))
            || ((sig) == (11))
            || ((sig) == (7))
            || ((sig) == (5))))
    {
        (*info).si_addr = (value as *mut ::libc::c_void);
    } else {
        (*info).si_pid = pid;
        (*info).si_uid = (uid as ::libc::uid_t);
        if ((code) < (0)) {
            if (((value) >> (32)) != 0) {
                (*info).si_value.sival_ptr = (value as *mut ::libc::c_void);
            } else {
                (*info).si_value.sival_int = (value as i32);
            }
        } else {
            (*info).si_status = status;
        }
    }
}
pub unsafe fn __cpp2rust_handle_info_5(
    mut sig: i32,
    mut code: i32,
    mut error: i32,
    mut pid: i32,
    mut uid: u32,
    mut status: i32,
    mut band: i64,
    mut fd: i32,
    mut value: u64,
) {
    let mut info: siginfo_t_struct = <siginfo_t_struct>::default();
    __cpp2rust_set_info_4(
        (&mut info as *mut siginfo_t_struct),
        sig,
        code,
        error,
        pid,
        uid,
        status,
        band,
        fd,
        value,
    );
    ((*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_3))[(sig) as usize]).unwrap()(
        sig,
        (&mut info as *mut siginfo_t_struct),
        std::ptr::null_mut(),
    );
}
pub unsafe fn sigemptyset_6(mut set: *mut __sigset_t_struct) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div((::std::mem::size_of::<u64>() as usize))))
        {
            'for_body: {
                (*set).__val[(i) as usize] = 0_u64;
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn sigaddset_7(mut set: *mut __sigset_t_struct, mut sig: i32) -> i32 {
    if (((sig) < (1)) || ((sig) > (64)) || ((sig) == (32)) || ((sig) == (33))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*set).__val[(0) as usize] |= ((1_u64) << ((sig) - (1)));
    return 0;
}
pub unsafe fn pthread_sigmask_8(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = 0;
    let mut mask: u64 = {
        let (__mask, __error) = libcc2rs::signal_mask(
            (if !(set).is_null() { how } else { -1_i32 }),
            (if !(set).is_null() {
                (*set).__val[(0) as usize]
            } else {
                0_u64
            }),
        );
        (&mut error as *mut i32).write(__error);
        __mask
    };
    if ((!(error != 0)) && (!(old).is_null())) {
        sigemptyset_6(old);
        (*old).__val[(0) as usize] = mask;
    }
    return error;
}
pub unsafe fn sigprocmask_9(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = pthread_sigmask_8(how, set, old);
    if (error != 0) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    return 0;
}
pub unsafe fn sigtimedwait_10(
    mut set: *const __sigset_t_struct,
    mut info: *mut siginfo_t_struct,
    mut time: *const ::libc::timespec,
) -> i32 {
    if ((!(time).is_null())
        && ((((*time).tv_sec) < (0 as ::libc::time_t))
            || (((*time).tv_nsec) < (0_i64))
            || (((*time).tv_nsec) >= (1000000000_i64))))
    {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    let mut f: [i64; 8] = [0_i64; 8];
    let mut sig: i32 = {
        let (__fields, __signal) = libcc2rs::wait_for_signal_info(
            ((*set).__val[(0) as usize]),
            (if !(time).is_null() {
                (*time).tv_sec
            } else {
                (-1_i32 as ::libc::time_t)
            } as i64),
            (if !(time).is_null() {
                (*time).tv_nsec
            } else {
                0_i64
            }),
        );
        (f.as_mut_ptr()).cast::<[i64; 8]>().write(__fields);
        __signal
    };
    if (((sig) > (0)) && (!(info).is_null())) {
        ({
            let _code: i32 = (f[(0) as usize] as i32);
            let _error: i32 = (f[(1) as usize] as i32);
            let _pid: i32 = (f[(2) as usize] as i32);
            let _uid: u32 = (f[(3) as usize] as u32);
            let _status: i32 = (f[(4) as usize] as i32);
            let _band: i64 = f[(5) as usize];
            let _fd: i32 = (f[(6) as usize] as i32);
            let _value: u64 = (f[(7) as usize] as u64);
            __cpp2rust_set_info_4(
                info, sig, _code, _error, _pid, _uid, _status, _band, _fd, _value,
            )
        });
    }
    return sig;
}
pub unsafe fn sigwaitinfo_11(
    mut set: *const __sigset_t_struct,
    mut info: *mut siginfo_t_struct,
) -> i32 {
    return sigtimedwait_10(set, info, std::ptr::null());
}
pub unsafe fn sigqueue_12(mut pid: i32, mut sig: i32, value: sigval) -> i32 {
    return libcc2rs::queue_signal((pid), (sig), (value.sival_ptr as u64));
}
pub unsafe fn sigaction_13(
    mut sig: i32,
    mut act: *const sigaction,
    mut old: *mut sigaction,
) -> i32 {
    let mut flags: i32 = if !(act).is_null() { (*act).sa_flags } else { 0 };
    let mut mask: u64 = if !(act).is_null() {
        (*act).sa_mask.__val[(0) as usize]
    } else {
        0_u64
    };
    let mut error: i32 = 0;
    let mut handler: Option<unsafe fn(i32)> = None;
    let mut previous: Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)> = None;
    if (((sig) > (0)) && ((sig) < (65))) {
        previous = (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_3))[(sig) as usize];
    }
    if ((!(act).is_null()) && ((((*act).sa_flags) & (4)) != 0)) {
        if (((sig) > (0)) && ((sig) < (65))) {
            (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_3))[(sig) as usize] =
                ((*act).__sigaction_handler.sa_sigaction);
        }
        libcc2rs::set_siginfo_handler_unsafe(
            (Some(
                __cpp2rust_handle_info_5 as unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64),
            )),
        );
    } else if !(act).is_null() {
        handler = ((*act).__sigaction_handler.sa_handler);
    }
    handler = libcc2rs::set_signal_action_unsafe(
        (sig),
        ((!((act).is_null())) as i32),
        (handler),
        (&mut flags as *mut i32),
        (&mut mask as *mut u64),
        (&mut error as *mut i32),
    );
    if (error != 0) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    if !(old).is_null() {
        (*old).sa_flags = flags;
        sigemptyset_6((&mut (*old).sa_mask as *mut __sigset_t_struct));
        (*old).sa_mask.__val[(0) as usize] = mask;
        if (((flags) & (4)) != 0) {
            ((*old).__sigaction_handler.sa_sigaction) = previous;
            return 0;
        }
        ((*old).__sigaction_handler.sa_handler) = handler;
    }
    return 0;
}
pub unsafe fn pselect_14(
    mut count: i32,
    mut in_: *mut ::libc::fd_set,
    mut out: *mut ::libc::fd_set,
    mut except: *mut ::libc::fd_set,
    mut time: *const ::libc::timespec,
    mut set: *const __sigset_t_struct,
) -> i32 {
    return libcc2rs::unsafe_signal::pselect(
        (count),
        [(in_), (out), (except)],
        (time),
        (((!((set).is_null())) as i32) != 0).then_some(
            (if !(set).is_null() {
                (*set).__val[(0) as usize]
            } else {
                0_u64
            }),
        ),
    );
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct signalfd_siginfo {
    pub ssi_signo: u32,
    pub ssi_errno: i32,
    pub ssi_code: i32,
    pub ssi_pid: u32,
    pub ssi_uid: u32,
    pub ssi_fd: i32,
    pub ssi_tid: u32,
    pub ssi_band: u32,
    pub ssi_overrun: u32,
    pub ssi_trapno: u32,
    pub ssi_status: i32,
    pub ssi_int: i32,
    pub ssi_ptr: u64,
    pub ssi_utime: u64,
    pub ssi_stime: u64,
    pub ssi_addr: u64,
    pub ssi_addr_lsb: u16,
    pub __pad2: u16,
    pub ssi_syscall: i32,
    pub ssi_call_addr: u64,
    pub ssi_arch: u32,
    pub __pad: [u8; 28],
}
pub unsafe fn signalfd_15(mut fd: i32, mut set: *const __sigset_t_struct, mut flags: i32) -> i32 {
    return libcc2rs::new_signalfd((fd), ((*set).__val[(0) as usize]), (flags));
}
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
pub struct linger {
    pub l_onoff: i32,
    pub l_linger: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct mmsghdr {
    pub msg_hdr: msghdr,
    pub msg_len: u32,
}
pub unsafe fn waitid_16(
    mut type_: u32,
    mut id: u32,
    mut info: *mut siginfo_t_struct,
    mut options: i32,
) -> i32 {
    let mut fields: [i32; 5] = [0_i32; 5];
    let mut result: i32 = {
        let (__fields, __result) = libcc2rs::wait_for_child((type_ as i32), (id), (options));
        (fields.as_mut_ptr()).cast::<[i32; 5]>().write(__fields);
        __result
    };
    if (((result) == (0)) && (!(info).is_null())) {
        (*info).si_signo = fields[(0) as usize];
        (*info).si_errno = 0;
        (*info).si_code = fields[(1) as usize];
        (*info).si_pid = fields[(2) as usize];
        (*info).si_uid = (fields[(3) as usize] as ::libc::uid_t);
        (*info).si_status = fields[(4) as usize];
    }
    return result;
}
pub static mut count_17: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn on_signal_18(mut s: i32) {
    {
        let __p = &mut (*libcc2rs::LazyStatic::get(&raw mut count_17));
        let __a = s;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v + __a);
    };
}
pub static mut object_19: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 7 });
pub unsafe fn on_info_20(mut s: i32, mut i: *mut siginfo_t_struct, mut c: *mut ::libc::c_void) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut count_17)),
        if (((*i).si_value.sival_ptr)
            == ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut object_19)) as *mut i32)
                as *mut ::libc::c_void))
        {
            (*((*i).si_value.sival_ptr as *mut i32))
        } else {
            -1_i32
        },
    );
}
pub unsafe fn queued_21() {
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut old: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_6((&mut set as *mut __sigset_t_struct));
    sigaddset_7((&mut set as *mut __sigset_t_struct), 10);
    sigaddset_7(
        (&mut set as *mut __sigset_t_struct),
        (__libc_current_sigrtmin_foreign()),
    );
    sigprocmask_9(
        0,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (&mut old as *mut __sigset_t_struct),
    );
    let mut i: siginfo_t_struct = <siginfo_t_struct>::default();
    let mut v: sigval = <sigval>::default();
    v.sival_int = 42;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sigqueue_12(libc::getpid(), (__libc_current_sigrtmin_foreign()), v)),
    );
    v.sival_int = 43;
    sigqueue_12(libc::getpid(), (__libc_current_sigrtmin_foreign()), v);
    let mut r: i32 = sigwaitinfo_11(
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (&mut i as *mut siginfo_t_struct),
    );
    libc::printf(
        (c"%d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (__libc_current_sigrtmin_foreign())) as i32),
        (i.si_value.sival_int),
        (((i.si_code) == (-1_i32)) as i32),
        (((i.si_pid) == (libc::getpid())) as i32),
    );
    let mut t: ::libc::timespec = ({
        let mut __record: ::libc::timespec = std::mem::zeroed();
        __record.tv_sec = (1 as ::libc::time_t);
        __record
    });
    r = sigtimedwait_10(
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (&mut i as *mut siginfo_t_struct),
        (&mut t as *mut ::libc::timespec).cast_const(),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (__libc_current_sigrtmin_foreign())) as i32),
        (i.si_value.sival_int),
    );
    t.tv_sec = (0 as ::libc::time_t);
    r = sigtimedwait_10(
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (&mut i as *mut siginfo_t_struct),
        (&mut t as *mut ::libc::timespec).cast_const(),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EAGAIN)) as i32),
    );
    libc::kill((libc::getpid()), (10));
    r = sigtimedwait_10(
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
        (&mut t as *mut ::libc::timespec).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (10)) as i32),
    );
    let mut a: sigaction = sigaction {
        __sigaction_handler: anon_2 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (a.__sigaction_handler.sa_sigaction) =
        Some(on_info_20 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void));
    a.sa_flags = 4;
    sigaction_13(
        12,
        (&mut a as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    v.sival_ptr = ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut object_19)) as *mut i32)
        as *mut ::libc::c_void);
    sigqueue_12(libc::getpid(), 12, v);
    libc::printf(
        (c"pointer %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17)))
            as i32),
    );
    sigprocmask_9(
        2,
        (&mut old as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
}
pub unsafe fn atomically_22() {
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut none: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_6((&mut none as *mut __sigset_t_struct));
    sigemptyset_6((&mut set as *mut __sigset_t_struct));
    sigaddset_7((&mut set as *mut __sigset_t_struct), 10);
    sigprocmask_9(
        0,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    let mut a: sigaction = sigaction {
        __sigaction_handler: anon_2 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (a.__sigaction_handler.sa_handler) = Some(on_signal_18 as unsafe fn(i32));
    sigaction_13(
        10,
        (&mut a as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    ::libcc2rs::volatile_store_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17)), 0);
    libc::kill((libc::getpid()), (10));
    let mut t: ::libc::timespec = ({
        let mut __record: ::libc::timespec = std::mem::zeroed();
        __record.tv_sec = (5 as ::libc::time_t);
        __record
    });
    let mut r: i32 = ppoll_0(
        std::ptr::null_mut(),
        (0 as ::libc::nfds_t),
        (&mut t as *mut ::libc::timespec).cast_const(),
        (&mut none as *mut __sigset_t_struct).cast_const(),
    );
    libc::printf(
        (c"ppoll %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINTR)) as i32),
        (((::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17))))
            == (10)) as i32),
    );
    libc::kill((libc::getpid()), (10));
    r = pselect_14(
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null(),
        (&mut none as *mut __sigset_t_struct).cast_const(),
    );
    libc::printf(
        (c"pselect %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINTR)) as i32),
        (((::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17))))
            == ((2) * (10))) as i32),
    );
    let mut p: [i32; 2] = [0_i32; 2];
    libc::pipe((p.as_mut_ptr()));
    libc::write(
        (p[(1) as usize]),
        (c"x".as_ptr().cast_mut() as *const ::libc::c_void),
        (1_usize),
    );
    let mut s: ::libc::fd_set = std::mem::zeroed::<::libc::fd_set>();
    {
        let mut __tmp_0 = { ((&mut s as *mut ::libc::fd_set) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<::libc::fd_set>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    libc::FD_SET((p[(0) as usize]), (&mut s as *mut ::libc::fd_set));
    r = pselect_14(
        ((p[(0) as usize]) + (1)),
        (&mut s as *mut ::libc::fd_set),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        (&mut t as *mut ::libc::timespec).cast_const(),
        std::ptr::null(),
    );
    libc::printf(
        (c"pselect %d %d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((libc::FD_ISSET(
            (p[(0) as usize]),
            ((&mut s as *mut ::libc::fd_set).cast_const()),
        ) as i32)
            != (0)) as i32),
        (::std::mem::size_of::<::libc::fd_set>()),
    );
    let mut f: [::libc::pollfd; 2] = [
        ({
            let mut __record: ::libc::pollfd = std::mem::zeroed();
            __record.fd = p[(0) as usize];
            __record.events = 1_i16;
            __record
        }),
        ({
            let mut __record: ::libc::pollfd = std::mem::zeroed();
            __record.fd = -1_i32;
            __record.events = 1_i16;
            __record
        }),
    ];
    r = ppoll_0(
        f.as_mut_ptr(),
        (2 as ::libc::nfds_t),
        std::ptr::null(),
        std::ptr::null(),
    );
    libc::printf(
        (c"ppoll %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((f[(0) as usize].revents as i32) == (1)) as i32),
        (f[(1) as usize].revents as i32),
    );
    let mut e: i32 = signalfd_15(
        -1_i32,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (524288_i32),
    );
    libc::kill((libc::getpid()), (10));
    let mut si: signalfd_siginfo = <signalfd_siginfo>::default();
    let mut n: isize = libc::read(
        (e),
        ((&mut si as *mut signalfd_siginfo) as *mut ::libc::c_void),
        (::std::mem::size_of::<signalfd_siginfo>()),
    );
    libc::printf(
        (c"signalfd %zd %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (((si.ssi_signo) == (10_u32)) as i32),
        (((si.ssi_pid) == ((libc::getpid()) as u32)) as i32),
    );
    libc::close((e));
}
pub unsafe fn children_23() {
    let mut p: i32 = fork_foreign();
    if ((p) == (0)) {
        libcc2rs::cpp2rust_quick_exit((9));
    }
    let mut i: siginfo_t_struct = <siginfo_t_struct>::default();
    let mut r: i32 = waitid_16(
        (1_u32),
        (p as u32),
        (&mut i as *mut siginfo_t_struct),
        ((4) | (16777216)),
    );
    libc::printf(
        (c"waitid %d %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((i.si_pid) == (p)) as i32),
        (i.si_status),
        (((i.si_code) == (1_i32)) as i32),
        (((i.si_signo) == (17)) as i32),
    );
    r = waitid_16((0_u32), 0_u32, (&mut i as *mut siginfo_t_struct), 4);
    libc::printf(
        (c"waitid %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((i.si_pid) == (p)) as i32),
    );
    r = waitid_16((0_u32), 0_u32, (&mut i as *mut siginfo_t_struct), 4);
    libc::printf(
        (c"waitid %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ECHILD)) as i32),
    );
}
pub unsafe fn descriptors_24() {
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut r: i32 = libc::close((500));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EBADF)) as i32),
    );
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    r = libc::fcntl(-1_i32 as i32, 1 as i32);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EBADF)) as i32),
    );
    let mut saved: i32 = libc::dup((0));
    libc::close((0));
    let mut fd: i32 = libc::open(
        (c"/dev/null".as_ptr().cast_mut()).cast_const() as *const i8,
        ::libc::O_RDONLY as i32,
    );
    libc::printf(
        (c"lowest %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (fd),
    );
    let mut c: libc::c_char = (0 as libc::c_char);
    libc::printf(
        (c"%zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::read(
            (0),
            ((&mut c as *mut libc::c_char) as *mut ::libc::c_void),
            (1_usize),
        )),
    );
    libc::dup2((saved), (0));
    libc::close((saved));
    let mut s: i32 = libc::socket((libc::AF_INET), (libc::SOCK_STREAM), (0));
    let mut t: ::libc::timeval = ({
        let mut __record: ::libc::timeval = std::mem::zeroed();
        __record.tv_usec = 20000_i64;
        __record
    });
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::setsockopt(
            (s),
            (libc::SOL_SOCKET),
            (20),
            ((&mut t as *mut ::libc::timeval) as *const ::libc::c_void),
            (::std::mem::size_of::<::libc::timeval>() as libc::socklen_t),
        )),
    );
    let mut l: linger = linger {
        l_onoff: 1,
        l_linger: 3,
    };
    let mut m: linger = <linger>::default();
    libc::setsockopt(
        (s),
        (libc::SOL_SOCKET),
        (13),
        ((&mut l as *mut linger) as *const ::libc::c_void),
        (::std::mem::size_of::<linger>() as libc::socklen_t),
    );
    let mut n: libc::socklen_t = (::std::mem::size_of::<linger>() as libc::socklen_t);
    libc::getsockopt(
        (s),
        (libc::SOL_SOCKET),
        (13),
        ((&mut m as *mut linger) as *mut ::libc::c_void),
        (&mut n as *mut libc::socklen_t),
    );
    libc::printf(
        (c"%d %d %u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (m.l_onoff),
        (m.l_linger),
        (n),
    );
    let mut type_: i32 = 0_i32;
    n = (::std::mem::size_of::<i32>() as libc::socklen_t);
    libc::getsockopt(
        (s),
        (libc::SOL_SOCKET),
        (3),
        ((&mut type_ as *mut i32) as *mut ::libc::c_void),
        (&mut n as *mut libc::socklen_t),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((type_) == (libc::SOCK_STREAM)) as i32),
    );
    libc::close((s));
}
pub unsafe fn kill_main_25(mut a: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::usleep((20000_u32));
    libc::kill((libc::getpid()), (10));
    libc::usleep((20000_u32));
    libc::write(
        (*(a as *mut i32)),
        (c"x".as_ptr().cast_mut() as *const ::libc::c_void),
        (1_usize),
    );
    return (0 as *mut ::libc::c_void);
}
pub unsafe fn restarted_26(mut flags: i32) {
    let mut a: sigaction = sigaction {
        __sigaction_handler: anon_2 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (a.__sigaction_handler.sa_handler) = Some(on_signal_18 as unsafe fn(i32));
    a.sa_flags = flags;
    sigaction_13(
        10,
        (&mut a as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    ::libcc2rs::volatile_store_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17)), 0);
    let mut t: u64 = 0_u64;
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_6((&mut set as *mut __sigset_t_struct));
    sigaddset_7((&mut set as *mut __sigset_t_struct), 10);
    let mut s: [i32; 2] = [0_i32; 2];
    libc::socketpair((1), (libc::SOCK_STREAM), (0), (s.as_mut_ptr()));
    sigprocmask_9(
        0,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(kill_main_25 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        ((&mut s[(1) as usize] as *mut i32) as *mut ::libc::c_void),
    );
    sigprocmask_9(
        1,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    let mut c: libc::c_char = (0 as libc::c_char);
    let mut n: isize = libc::read(
        (s[(0) as usize]),
        ((&mut c as *mut libc::c_char) as *mut ::libc::c_void),
        (1_usize),
    );
    libc::printf(
        (c"read %zd %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (if ((n) < (0_isize)) {
            (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINTR)) as i32)
        } else {
            (c as i32)
        }),
        (((::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17))))
            == (10)) as i32),
    );
    libc::pthread_join((t), (std::ptr::null_mut()));
    libc::close((s[(0) as usize]));
    libc::close((s[(1) as usize]));
}
pub static mut m_27: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut cond_28: libcc2rs::LazyStatic<::libc::pthread_cond_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut ready_29: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn kill_later_30(mut a: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::usleep((20000_u32));
    libc::kill((libc::getpid()), (10));
    libc::usleep((30000_u32));
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_27)) as *mut ::libc::pthread_mutex_t),
    );
    libc::printf(
        (c"during wait %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17))))
            == (10)) as i32),
    );
    (*libcc2rs::LazyStatic::get(&raw mut ready_29)) = 1;
    libc::pthread_cond_signal(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut cond_28)) as *mut ::libc::pthread_cond_t),
    );
    libc::pthread_mutex_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_27)) as *mut ::libc::pthread_mutex_t),
    );
    return (0 as *mut ::libc::c_void);
}
pub unsafe fn waiting_31() {
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_6((&mut set as *mut __sigset_t_struct));
    sigaddset_7((&mut set as *mut __sigset_t_struct), 10);
    sigprocmask_9(
        0,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        (&mut t as *mut u64),
        (std::ptr::null()),
        (Some(kill_later_30 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (0 as *mut ::libc::c_void),
    );
    sigprocmask_9(
        1,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    ::libcc2rs::volatile_store_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_17)), 0);
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_27)) as *mut ::libc::pthread_mutex_t),
    );
    'loop_: while !((*libcc2rs::LazyStatic::get(&raw mut ready_29)) != 0) {
        libc::pthread_cond_wait(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut cond_28))
                as *mut ::libc::pthread_cond_t),
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_27)) as *mut ::libc::pthread_mutex_t),
        );
    }
    libc::pthread_mutex_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_27)) as *mut ::libc::pthread_mutex_t),
    );
    libc::pthread_join((t), (std::ptr::null_mut()));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::setvbuf((c_stdout()), (std::ptr::null_mut()), (2), (0_usize));
    queued_21();
    atomically_22();
    children_23();
    descriptors_24();
    restarted_26(0);
    restarted_26(268435456);
    waiting_31();
    return 0;
}
::libcc2rs::foreign_function_unsafe!(__libc_current_sigrtmin_foreign = __libc_current_sigrtmin() -> i32 );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_3);
    libcc2rs::LazyStatic::get(&raw mut count_17);
    libcc2rs::LazyStatic::get(&raw mut object_19);
    libcc2rs::LazyStatic::get(&raw mut m_27);
    libcc2rs::LazyStatic::get(&raw mut cond_28);
    libcc2rs::LazyStatic::get(&raw mut ready_29);
}
