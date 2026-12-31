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
    pub _function: Option<unsafe fn(sigval)>,
    pub _attribute: *mut ::libc::pthread_attr_t,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_0 {
    pub _tid: i32,
    pub _sigev_thread: anon_1,
    pub _pad: [i32; 6],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sigevent {
    pub sigev_value: sigval,
    pub sigev_signo: i32,
    pub sigev_notify: i32,
    pub _sigev_un: anon_0,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_timer_event {
    pub function: Option<unsafe fn(sigval)>,
    pub value: sigval,
}
pub unsafe fn __cpp2rust_run_timer_2(mut arg: *mut ::libc::c_void) {
    let mut event: *mut __cpp2rust_timer_event = (arg as *mut __cpp2rust_timer_event);
    ({
        let _arg0: sigval = (*event).value;
        ((*event).function).unwrap()(_arg0)
    });
}
pub unsafe fn timer_create_3(
    mut clock: i32,
    mut event: *mut sigevent,
    mut timer: *mut *mut ::libc::c_void,
) -> i32 {
    let mut id: i64 = 0_i64;
    if ((!(event).is_null()) && (((*event).sigev_notify) == (2))) {
        let mut copy: *mut __cpp2rust_timer_event =
            ((c_malloc((::std::mem::size_of::<__cpp2rust_timer_event>())))
                as *mut __cpp2rust_timer_event);
        ((*copy).function) = ((*event)._sigev_un._sigev_thread._function);
        (*copy).value = (*event).sigev_value;
        id = libcc2rs::unsafe_timer::create_thread(
            (clock),
            (Some(__cpp2rust_run_timer_2 as unsafe fn(*mut ::libc::c_void))),
            (copy as *mut ::libc::c_void),
        );
    } else if !(event).is_null() {
        let mut thread: i32 = 0;
        if (((*event).sigev_notify) == (4)) {
            thread = (*event)._sigev_un._tid;
        }
        id = libcc2rs::new_timer(
            (clock),
            ((*event).sigev_notify),
            ((*event).sigev_signo),
            ((*event).sigev_value.sival_ptr as u64),
            (thread),
        );
    } else {
        id = libcc2rs::new_timer((clock), (-1_i32), (0), (0_u64), (0));
    }
    if ((id) < (0_i64)) {
        return -1_i32;
    }
    (*timer) = (id as *mut ::libc::c_void);
    return 0;
}
pub unsafe fn timer_delete_4(mut timer: *mut ::libc::c_void) -> i32 {
    return libcc2rs::delete_timer((timer as i64));
}
pub unsafe fn timer_settime_5(
    mut timer: *mut ::libc::c_void,
    mut flags: i32,
    mut value: *const itimerspec,
    mut old: *mut itimerspec,
) -> i32 {
    let mut time: [i64; 4] = [
        ((*value).it_interval.tv_sec as i64),
        (*value).it_interval.tv_nsec,
        ((*value).it_value.tv_sec as i64),
        (*value).it_value.tv_nsec,
    ];
    let mut old_time: [i64; 4] = [0_i64; 4];
    let mut result: i32 = {
        let (__old, __result) = libcc2rs::set_timer(
            (timer as i64),
            (flags),
            ((time.as_mut_ptr()).cast_const()).cast::<[i64; 4]>().read(),
        );
        (old_time.as_mut_ptr()).cast::<[i64; 4]>().write(__old);
        __result
    };
    if (((result) == (0)) && (!(old).is_null())) {
        (*old).it_interval.tv_sec = (old_time[(0) as usize] as ::libc::time_t);
        (*old).it_interval.tv_nsec = old_time[(1) as usize];
        (*old).it_value.tv_sec = (old_time[(2) as usize] as ::libc::time_t);
        (*old).it_value.tv_nsec = old_time[(3) as usize];
    }
    return result;
}
pub unsafe fn timer_gettime_6(mut timer: *mut ::libc::c_void, mut value: *mut itimerspec) -> i32 {
    let mut time: [i64; 4] = [0_i64; 4];
    let mut result: i32 = {
        let (__time, __result) = libcc2rs::time_of_timer((timer as i64));
        (time.as_mut_ptr()).cast::<[i64; 4]>().write(__time);
        __result
    };
    if ((result) == (0)) {
        (*value).it_interval.tv_sec = (time[(0) as usize] as ::libc::time_t);
        (*value).it_interval.tv_nsec = time[(1) as usize];
        (*value).it_value.tv_sec = (time[(2) as usize] as ::libc::time_t);
        (*value).it_value.tv_nsec = time[(3) as usize];
    }
    return result;
}
pub unsafe fn timer_getoverrun_7(mut timer: *mut ::libc::c_void) -> i32 {
    return libcc2rs::overrun_of_timer((timer as i64));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_8 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_8,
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
pub struct __sigset_t_struct {
    pub __val: [u64; 16],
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
pub union anon_9 {
    pub sa_handler: Option<unsafe fn(i32)>,
    pub sa_sigaction: Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sigaction {
    pub __sigaction_handler: anon_9,
    pub sa_mask: __sigset_t_struct,
    pub sa_flags: i32,
    pub sa_restorer: Option<unsafe fn()>,
}
pub static mut __cpp2rust_actions_10: libcc2rs::LazyStatic<
    [Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>; 65],
> = libcc2rs::LazyStatic::new(|| unsafe { [None; 65] });
pub unsafe fn __cpp2rust_set_info_11(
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
pub unsafe fn __cpp2rust_handle_info_12(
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
    __cpp2rust_set_info_11(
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
    ((*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_10))[(sig) as usize]).unwrap()(
        sig,
        (&mut info as *mut siginfo_t_struct),
        std::ptr::null_mut(),
    );
}
pub unsafe fn sigemptyset_13(mut set: *mut __sigset_t_struct) -> i32 {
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
pub unsafe fn sigaction_14(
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
        previous = (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_10))[(sig) as usize];
    }
    if ((!(act).is_null()) && ((((*act).sa_flags) & (4)) != 0)) {
        if (((sig) > (0)) && ((sig) < (65))) {
            (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_10))[(sig) as usize] =
                ((*act).__sigaction_handler.sa_sigaction);
        }
        libcc2rs::set_siginfo_handler_unsafe(
            (Some(
                __cpp2rust_handle_info_12 as unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64),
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
        sigemptyset_13((&mut (*old).sa_mask as *mut __sigset_t_struct));
        (*old).sa_mask.__val[(0) as usize] = mask;
        if (((flags) & (4)) != 0) {
            ((*old).__sigaction_handler.sa_sigaction) = previous;
            return 0;
        }
        ((*old).__sigaction_handler.sa_handler) = handler;
    }
    return 0;
}
pub static mut count_15: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut value_16: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn h_17(mut s: i32, mut i: *mut siginfo_t_struct, mut c: *mut ::libc::c_void) {
    {
        let __p = &mut (*libcc2rs::LazyStatic::get(&raw mut count_15));
        let __a = 1 as i32;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v.wrapping_add(__a));
    };
    ::libcc2rs::volatile_store_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut value_16)),
        (*i).si_value.sival_int,
    );
}
pub static mut runs_18: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut m_19: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut cv_20: libcc2rs::LazyStatic<::libc::pthread_cond_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub unsafe fn run_21(mut v: sigval) {
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_19)) as *mut ::libc::pthread_mutex_t),
    );
    (*libcc2rs::LazyStatic::get(&raw mut runs_18)) += (*(v.sival_ptr as *mut i32));
    libc::pthread_cond_signal(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut cv_20)) as *mut ::libc::pthread_cond_t),
    );
    libc::pthread_mutex_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_19)) as *mut ::libc::pthread_mutex_t),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: sigaction = sigaction {
        __sigaction_handler: anon_9 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (a.__sigaction_handler.sa_sigaction) =
        Some(h_17 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void));
    a.sa_flags = 4;
    sigaction_14(
        ((__libc_current_sigrtmin_foreign()) + (1)),
        (&mut a as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    let mut t: *mut ::libc::c_void = std::ptr::null_mut();
    let mut u: *mut ::libc::c_void = std::ptr::null_mut();
    let mut w: *mut ::libc::c_void = std::ptr::null_mut();
    let mut e: sigevent = <sigevent>::default();
    {
        let mut __tmp_0 = { ((&mut e as *mut sigevent) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<sigevent>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::std::mem::size_of::<sigevent>()),
    );
    e.sigev_notify = (0_i32);
    e.sigev_signo = ((__libc_current_sigrtmin_foreign()) + (1));
    e.sigev_value.sival_int = 5;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (timer_create_3(
            libc::CLOCK_MONOTONIC,
            (&mut e as *mut sigevent),
            (&mut t as *mut *mut ::libc::c_void),
        )),
    );
    let mut i: itimerspec = itimerspec {
        it_interval: ({
            let mut __record: ::libc::timespec = std::mem::zeroed();
            __record.tv_nsec = 5000000_i64;
            __record
        }),
        it_value: ({
            let mut __record: ::libc::timespec = std::mem::zeroed();
            __record.tv_nsec = 10000000_i64;
            __record
        }),
    };
    let mut o: itimerspec = <itimerspec>::default();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (timer_settime_5(
            t,
            0,
            (&mut i as *mut itimerspec).cast_const(),
            std::ptr::null_mut(),
        )),
    );
    'loop_: while ((::libcc2rs::volatile_load_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut count_15)),
    )) < (3))
    {
        libcc2rs::pause();
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut value_16)))),
    );
    timer_gettime_6(t, (&mut o as *mut itimerspec));
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((o.it_interval.tv_nsec) == (5000000_i64)) as i32),
        (((o.it_value.tv_nsec) <= (5000000_i64)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((timer_getoverrun_7(t)) >= (0)) as i32),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (timer_delete_4(t)),
    );
    let mut step: i32 = 2;
    e.sigev_notify = (2_i32);
    e.sigev_value.sival_ptr = ((&mut step as *mut i32) as *mut ::libc::c_void);
    (e._sigev_un._sigev_thread._function) = Some(run_21 as unsafe fn(sigval));
    e._sigev_un._sigev_thread._attribute = std::ptr::null_mut();
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (timer_create_3(
            libc::CLOCK_REALTIME,
            (&mut e as *mut sigevent),
            (&mut u as *mut *mut ::libc::c_void),
        )),
    );
    timer_settime_5(
        u,
        0,
        (&mut i as *mut itimerspec).cast_const(),
        (&mut o as *mut itimerspec),
    );
    libc::printf(
        (c"%ld %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (o.it_value.tv_sec as i64),
        (o.it_value.tv_nsec),
    );
    libc::pthread_mutex_lock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_19)) as *mut ::libc::pthread_mutex_t),
    );
    'loop_: while ((*libcc2rs::LazyStatic::get(&raw mut runs_18)) < (6)) {
        libc::pthread_cond_wait(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut cv_20)) as *mut ::libc::pthread_cond_t),
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_19)) as *mut ::libc::pthread_mutex_t),
        );
    }
    libc::pthread_mutex_unlock(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_19)) as *mut ::libc::pthread_mutex_t),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (timer_delete_4(u)),
    );
    e.sigev_notify = (1_i32);
    timer_create_3(
        libc::CLOCK_MONOTONIC,
        (&mut e as *mut sigevent),
        (&mut w as *mut *mut ::libc::c_void),
    );
    i.it_value.tv_sec = (100 as ::libc::time_t);
    timer_settime_5(
        w,
        0,
        (&mut i as *mut itimerspec).cast_const(),
        std::ptr::null_mut(),
    );
    timer_gettime_6(w, (&mut o as *mut itimerspec));
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((o.it_value.tv_sec as i64) + (1_i64)),
    );
    timer_delete_4(w);
    let mut r: i32 = timer_create_3(
        12345,
        (&mut e as *mut sigevent),
        (&mut w as *mut *mut ::libc::c_void),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32),
    );
    return 0;
}
::libcc2rs::foreign_function_unsafe!(__libc_current_sigrtmin_foreign = __libc_current_sigrtmin() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_10);
    libcc2rs::LazyStatic::get(&raw mut count_15);
    libcc2rs::LazyStatic::get(&raw mut value_16);
    libcc2rs::LazyStatic::get(&raw mut runs_18);
    libcc2rs::LazyStatic::get(&raw mut m_19);
    libcc2rs::LazyStatic::get(&raw mut cv_20);
}
