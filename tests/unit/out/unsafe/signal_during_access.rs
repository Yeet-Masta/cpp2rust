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
pub unsafe fn sigaction_5(mut sig: i32, mut act: *const sigaction, mut old: *mut sigaction) -> i32 {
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
pub static mut n_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut total_7: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| unsafe { 0_i64 });
pub unsafe fn h_8(mut s: i32) {
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_6));
        let __a = 1 as i32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a));
    };
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)),
        ((::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)),
        )) + (1_i64)),
    );
}
pub unsafe fn info_9(mut s: i32, mut i: *mut siginfo_t_struct, mut c: *mut ::libc::c_void) {
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_6));
        let __a = ((((*i).si_signo) == (s)) as i32);
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v + __a);
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut sa: sigaction = sigaction {
        __sigaction_handler: anon_0 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (sa.__sigaction_handler.sa_handler) = Some(h_8 as unsafe fn(i32));
    sa.sa_flags = 268435456;
    sigemptyset_4((&mut sa.sa_mask as *mut __sigset_t_struct));
    sigaction_5(
        14,
        (&mut sa as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    let mut sb: sigaction = sigaction {
        __sigaction_handler: anon_0 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (sb.__sigaction_handler.sa_sigaction) =
        Some(info_9 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void));
    sb.sa_flags = 4;
    sigemptyset_4((&mut sb.sa_mask as *mut __sigset_t_struct));
    sigaction_5(
        10,
        (&mut sb as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                ualarm_foreign(200_u32, 200_u32);
                'loop_: while ((::libcc2rs::volatile_load_unsafe(
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_6)),
                )) < ((300) * ((i) + (1))))
                {}
                ualarm_foreign(0_u32, 0_u32);
            }
            i.postfix_inc();
        }
    }
    let mut before: i64 = ::libcc2rs::volatile_load_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)),
    );
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)),
        0_i64,
    );
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7));
        let __a = 5_i64;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i64| __v + __a);
    };
    {
        let __p = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7));
        let __a = 1 as i64;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
    };
    libc::printf(
        (c"%d %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((before) >= (900_i64)) as i32),
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut total_7)),
        )),
    );
    ::libcc2rs::volatile_store_unsafe(
        &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_6)),
        0,
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (1000)) {
            'for_body: {
                libc::kill((libc::getpid()), (10));
            }
            i.postfix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut n_6)),
        )),
    );
    0
}
::libcc2rs::foreign_function_unsafe!(ualarm_foreign = ualarm(a0: u32 , a1: u32 , ) -> u32 );
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_actions_1);
    std::cell::LazyCell::force(&*&raw const n_6);
    std::cell::LazyCell::force(&*&raw const total_7);
}
