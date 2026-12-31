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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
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
pub union anon_0 {
    pub sa_handler: Option<unsafe fn(i32)>,
    pub sa_sigaction: Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sigaction {
    pub __sigaction_handler: anon_0,
    pub sa_mask: __sigset_t_struct,
    pub sa_flags: i32,
    pub sa_restorer: Option<unsafe fn()>,
}
pub static mut __cpp2rust_actions_1: std::cell::LazyCell<
    [Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>; 65],
> = std::cell::LazyCell::new(|| unsafe { [None; 65] });
pub unsafe fn __cpp2rust_set_info_2(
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
pub unsafe fn __cpp2rust_handle_info_3(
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
    __cpp2rust_set_info_2(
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
    ((*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_actions_1))[(sig) as usize])
        .unwrap()(
        sig,
        (&mut info as *mut siginfo_t_struct),
        std::ptr::null_mut(),
    );
}
pub unsafe fn sigemptyset_4(mut set: *mut __sigset_t_struct) -> i32 {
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
pub unsafe fn sigfillset_5(mut set: *mut __sigset_t_struct) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while ((i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div((::std::mem::size_of::<u64>() as usize))))
        {
            'for_body: {
                (*set).__val[(i) as usize] = !0_u64;
            }
            i.prefix_inc();
        }
    }
    (*set).__val[(0) as usize] = !((3_u64) << (31));
    return 0;
}
pub unsafe fn sigaddset_6(mut set: *mut __sigset_t_struct, mut sig: i32) -> i32 {
    if (((sig) < (1)) || ((sig) > (64)) || ((sig) == (32)) || ((sig) == (33))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*set).__val[(0) as usize] |= ((1_u64) << ((sig) - (1)));
    return 0;
}
pub unsafe fn sigismember_7(mut set: *const __sigset_t_struct, mut sig: i32) -> i32 {
    if (((sig) < (1)) || ((sig) > (64))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    return (((((*set).__val[(0) as usize]) >> ((sig) - (1))) & (1_u64)) as i32);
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
        sigemptyset_4(old);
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
pub unsafe fn sigpending_10(mut set: *mut __sigset_t_struct) -> i32 {
    sigemptyset_4(set);
    (*set).__val[(0) as usize] = libcc2rs::pending_signals();
    return 0;
}
pub unsafe fn sigsuspend_11(mut set: *const __sigset_t_struct) -> i32 {
    return libcc2rs::suspend_until_signal(((*set).__val[(0) as usize]));
}
pub unsafe fn sigwait_12(mut set: *const __sigset_t_struct, mut sig: *mut i32) -> i32 {
    return {
        let (__signal, __error) = libcc2rs::wait_for_signal(((*set).__val[(0) as usize]));
        (sig).write(__signal);
        __error
    };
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
        previous =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_actions_1))[(sig) as usize];
    }
    if ((!(act).is_null()) && ((((*act).sa_flags) & (4)) != 0)) {
        if (((sig) > (0)) && ((sig) < (65))) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_actions_1))
                [(sig) as usize] = ((*act).__sigaction_handler.sa_sigaction);
        }
        libcc2rs::set_siginfo_handler_unsafe(
            (Some(
                __cpp2rust_handle_info_3 as unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64),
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
        sigemptyset_4((&mut (*old).sa_mask as *mut __sigset_t_struct));
        (*old).sa_mask.__val[(0) as usize] = mask;
        if (((flags) & (4)) != 0) {
            ((*old).__sigaction_handler.sa_sigaction) = previous;
            return 0;
        }
        ((*old).__sigaction_handler.sa_handler) = handler;
    }
    return 0;
}
pub static mut n_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut code_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut ok_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut value_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn h_18(mut s: i32) {
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14));
        let __a = s;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v + __a);
    };
}
pub unsafe fn info_19(mut s: i32, mut i: *mut siginfo_t_struct, mut c: *mut ::libc::c_void) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        s,
    );
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut code_15)),
        (*i).si_code,
    );
    {
        let __a = (((((*i).si_pid) == (libc::getpid()))
            && (((*i).si_uid) == (libc::getuid()))
            && (((*i).si_signo) == (s))) as i32);
        ::libcc2rs::volatile_store_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ok_16)),
            __a,
        )
    };
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut value_17)),
        (*i).si_value.sival_int,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut sa: sigaction = <sigaction>::default();
    let mut old: sigaction = <sigaction>::default();
    {
        let mut __tmp_0 = { ((&mut sa as *mut sigaction) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<sigaction>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    (sa.__sigaction_handler.sa_handler) = Some(h_18 as unsafe fn(i32));
    sigemptyset_4((&mut sa.sa_mask as *mut __sigset_t_struct));
    sigaddset_6((&mut sa.sa_mask as *mut __sigset_t_struct), 12);
    sa.sa_flags = 268435456;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sigaction_13(
            10,
            (&mut sa as *mut sigaction).cast_const(),
            (&mut old as *mut sigaction),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old.__sigaction_handler.sa_handler).is_none()) as i32),
    );
    libcc2rs::raise_signal_unsafe((10));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        )) == (10)) as i32),
    );
    sigaction_13(10, std::ptr::null(), (&mut old as *mut sigaction));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old.__sigaction_handler.sa_handler) == (Some(h_18 as unsafe fn(i32)))) as i32),
        (sigismember_7(
            (&mut old.sa_mask as *mut __sigset_t_struct).cast_const(),
            12,
        )),
        (sigismember_7((&mut old.sa_mask as *mut __sigset_t_struct).cast_const(), 2)),
    );
    let mut si: sigaction = sigaction {
        __sigaction_handler: anon_0 {
            sa_sigaction: Some(
                info_19 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void),
            ),
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 4,
        sa_restorer: None,
    };
    sigemptyset_4((&mut si.sa_mask as *mut __sigset_t_struct));
    sigaction_13(
        10,
        (&mut si as *mut sigaction).cast_const(),
        (&mut old as *mut sigaction),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old.__sigaction_handler.sa_handler) == (Some(h_18 as unsafe fn(i32)))) as i32),
    );
    libc::kill((libc::getpid()), (10));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        )) == (10)) as i32),
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut code_15)),
        )) == (0_i32)) as i32),
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ok_16)),
        )),
    );
    sigaction_13(10, std::ptr::null(), (&mut old as *mut sigaction));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((old.__sigaction_handler.sa_sigaction)
            == (Some(info_19 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void))))
            as i32),
        ((((old.sa_flags) & (4)) != (0)) as i32),
    );
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut prev: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut pend: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_4((&mut set as *mut __sigset_t_struct));
    sigaddset_6((&mut set as *mut __sigset_t_struct), 12);
    libcc2rs::set_signal_handler_unsafe((12), (Some(h_18 as unsafe fn(i32))));
    sigprocmask_9(
        0,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (&mut prev as *mut __sigset_t_struct),
    );
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        0,
    );
    libcc2rs::raise_signal_unsafe((12));
    sigpending_10((&mut pend as *mut __sigset_t_struct));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        )),
        (sigismember_7((&mut pend as *mut __sigset_t_struct).cast_const(), 12)),
    );
    sigprocmask_9(
        2,
        (&mut prev as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        )) == (12)) as i32),
    );
    sigprocmask_9(
        0,
        (&mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    libc::kill((libc::getpid()), (12));
    let mut got: i32 = 0;
    sigwait_12(
        (&mut set as *mut __sigset_t_struct).cast_const(),
        (&mut got as *mut i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((got) == (12)) as i32),
    );
    libc::kill((libc::getpid()), (12));
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        0,
    );
    let mut none: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_4((&mut none as *mut __sigset_t_struct));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sigsuspend_11((&mut none as *mut __sigset_t_struct).cast_const())),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINTR)) as i32),
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        )) == (12)) as i32),
    );
    sa.sa_flags = -2147483648_i32;
    sigaction_13(
        10,
        (&mut sa as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        0,
    );
    libcc2rs::raise_signal_unsafe((10));
    sigaction_13(10, std::ptr::null(), (&mut old as *mut sigaction));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_14)),
        )) == (10)) as i32),
        (((old.__sigaction_handler.sa_handler).is_none()) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sigaction_13(
            9,
            (&mut sa as *mut sigaction).cast_const(),
            std::ptr::null_mut(),
        )),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sigaddset_6((&mut set as *mut __sigset_t_struct), 99)),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32),
    );
    sigfillset_5((&mut set as *mut __sigset_t_struct));
    libc::printf(
        (c"%d %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sigismember_7((&mut set as *mut __sigset_t_struct).cast_const(), 15)),
        (::std::mem::size_of::<siginfo_t_struct>()),
        (::std::mem::size_of::<sigaction>()),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_actions_1);
    std::cell::LazyCell::force(&*&raw const n_14);
    std::cell::LazyCell::force(&*&raw const code_15);
    std::cell::LazyCell::force(&*&raw const ok_16);
    std::cell::LazyCell::force(&*&raw const value_17);
}
