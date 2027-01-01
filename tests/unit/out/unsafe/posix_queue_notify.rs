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
pub struct mq_attr {
    pub mq_flags: i64,
    pub mq_maxmsg: i64,
    pub mq_msgsize: i64,
    pub mq_curmsgs: i64,
    pub __pad: [i64; 4],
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
    if ((code) > (0)) && ((sig) == (29)) {
        (*info).si_band = band;
        (*info).si_fd = fd;
    } else if ((code) > (0))
        && (((sig) == (4)) || ((sig) == (8)) || ((sig) == (11)) || ((sig) == (7)) || ((sig) == (5)))
    {
        (*info).si_addr = value as *mut ::libc::c_void;
    } else {
        (*info).si_pid = pid;
        (*info).si_uid = uid as ::libc::uid_t;
        if (code) < (0) {
            if ((value) >> (32)) != 0 {
                (*info).si_value.sival_ptr = value as *mut ::libc::c_void;
            } else {
                (*info).si_value.sival_int = value as i32;
            }
        } else {
            (*info).si_status = status;
        }
    }
}
pub unsafe fn sigemptyset_3(mut set: *mut __sigset_t_struct) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize))
        {
            'for_body: {
                (*set).__val[(i) as usize] = 0_u64;
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn sigaddset_4(mut set: *mut __sigset_t_struct, mut sig: i32) -> i32 {
    if ((sig) < (1)) || ((sig) > (64)) || ((sig) == (32)) || ((sig) == (33)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*set).__val[(0) as usize] |= (1_u64) << ((sig) - (1));
    return 0;
}
pub unsafe fn pthread_sigmask_5(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = 0;
    let mut mask: u64 = {
        let (__mask, __error) = libcc2rs::signal_mask(
            if !(set).is_null() { how } else { -1_i32 },
            if !(set).is_null() {
                (*set).__val[(0) as usize]
            } else {
                0_u64
            },
        );
        (&mut error as *mut i32).write(__error);
        __mask
    };
    if (!(error != 0)) && (!(old).is_null()) {
        sigemptyset_3(old);
        (*old).__val[(0) as usize] = mask;
    }
    return error;
}
pub unsafe fn sigprocmask_6(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = pthread_sigmask_5(how, set, old);
    if error != 0 {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    return 0;
}
pub unsafe fn sigtimedwait_7(
    mut set: *const __sigset_t_struct,
    mut info: *mut siginfo_t_struct,
    mut time: *const ::libc::timespec,
) -> i32 {
    if (!(time).is_null())
        && ((((*time).tv_sec) < (0 as ::libc::time_t))
            || (((*time).tv_nsec) < (0_i64))
            || (((*time).tv_nsec) >= (1000000000_i64)))
    {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    let mut f: [i64; 8] = [0_i64; 8];
    let mut sig: i32 = {
        let (__fields, __signal) = libcc2rs::wait_for_signal_info(
            (*set).__val[(0) as usize],
            if !(time).is_null() {
                (*time).tv_sec
            } else {
                -1_i32 as ::libc::time_t
            } as i64,
            if !(time).is_null() {
                (*time).tv_nsec
            } else {
                0_i64
            },
        );
        (f.as_mut_ptr()).cast::<[i64; 8]>().write(__fields);
        __signal
    };
    if ((sig) > (0)) && (!(info).is_null()) {
        {
            let _code: i32 = f[(0) as usize] as i32;
            let _error: i32 = f[(1) as usize] as i32;
            let _pid: i32 = f[(2) as usize] as i32;
            let _uid: u32 = f[(3) as usize] as u32;
            let _status: i32 = f[(4) as usize] as i32;
            let _band: i64 = f[(5) as usize];
            let _fd: i32 = f[(6) as usize] as i32;
            let _value: u64 = f[(7) as usize] as u64;
            __cpp2rust_set_info_2(
                info, sig, _code, _error, _pid, _uid, _status, _band, _fd, _value,
            )
        };
    }
    return sig;
}
pub unsafe fn sigwaitinfo_8(
    mut set: *const __sigset_t_struct,
    mut info: *mut siginfo_t_struct,
) -> i32 {
    return sigtimedwait_7(set, info, std::ptr::null());
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_queue_event {
    pub __event: sigevent,
    pub __queue: i32,
    pub __is_cancelled: i32,
}
pub static mut __cpp2rust_queue_event_9: libcc2rs::LazyStatic<*mut __cpp2rust_queue_event> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn __cpp2rust_wait_for_message_10(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut event: *mut __cpp2rust_queue_event = arg as *mut __cpp2rust_queue_event;
    let mut queue: ::libc::pollfd = {
        let mut __record: ::libc::pollfd = std::mem::zeroed();
        __record.fd = (*event).__queue;
        __record.events = 1_i16;
        __record
    };
    'loop_: while (!((*event).__is_cancelled != 0))
        && ((libc::poll(&mut queue as *mut ::libc::pollfd, 1 as ::libc::nfds_t, 10)) == (0))
    {}
    if !((*event).__is_cancelled != 0) {
        (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_queue_event_9)) = std::ptr::null_mut();
        {
            let _arg0: sigval = (*event).__event.sigev_value;
            ((*event).__event._sigev_un._sigev_thread._function).unwrap()(_arg0)
        };
    }
    c_free(event as *mut ::libc::c_void);
    return std::ptr::null_mut();
}
pub unsafe fn mq_notify_11(mut queue: i32, mut event: *const sigevent) -> i32 {
    if (!(*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_queue_event_9)).is_null())
        && (!(!(event).is_null()))
    {
        (*(*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_queue_event_9))).__is_cancelled = 1;
        (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_queue_event_9)) = std::ptr::null_mut();
        return 0;
    }
    if !(!(event).is_null()) {
        return libcc2rs::c_mq_notify(queue, -1_i32, 0, 0_u64);
    }
    if ((*event).sigev_notify) != (2_i32) {
        return libcc2rs::c_mq_notify(
            queue,
            (*event).sigev_notify,
            (*event).sigev_signo,
            (*event).sigev_value.sival_ptr as u64,
        );
    }
    let mut copy: *mut __cpp2rust_queue_event =
        (c_calloc(1_usize, ::std::mem::size_of::<__cpp2rust_queue_event>()))
            as *mut __cpp2rust_queue_event;
    (*copy).__event = *event;
    (*copy).__queue = queue;
    (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_queue_event_9)) = copy;
    let mut thread: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        &mut thread as *mut u64,
        std::ptr::null(),
        Some(
            __cpp2rust_wait_for_message_10 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void,
        ),
        copy as *mut ::libc::c_void,
    );
    libc::pthread_detach(thread);
    return 0;
}
pub static mut queue_12: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut done_13: libcc2rs::LazyStatic<::libc::sem_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub unsafe fn on_message_14(mut value: sigval) {
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_3(&mut set as *mut __sigset_t_struct);
    sigaddset_4(&mut set as *mut __sigset_t_struct, 10);
    pthread_sigmask_5(
        0,
        (&raw mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    let mut text: [libc::c_char; 16] = [0 as libc::c_char; 16];
    {
        let ___msg_ptr: *mut libc::c_char = text.as_mut_ptr();
        let ___msg_len: usize = ::std::mem::size_of::<[libc::c_char; 16]>();
        mq_receive_foreign(
            *libcc2rs::LazyStatic::get(&raw mut queue_12),
            ___msg_ptr,
            ___msg_len,
            std::ptr::null_mut(),
        )
    };
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        text.as_mut_ptr(),
        value.sival_int,
    );
    libc::sem_post(&raw mut (*libcc2rs::LazyStatic::get(&raw mut done_13)) as *mut ::libc::sem_t);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_3(&mut set as *mut __sigset_t_struct);
    sigaddset_4(&mut set as *mut __sigset_t_struct, 10);
    sigprocmask_6(
        0,
        (&raw mut set as *mut __sigset_t_struct).cast_const(),
        std::ptr::null_mut(),
    );
    let mut name: [libc::c_char; 64] = [0 as libc::c_char; 64];
    libc::snprintf(
        name.as_mut_ptr() as *mut libc::c_char,
        ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
        (c"/cpp2rust-notify-%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::getpid()) as i32,
    );
    let mut attr: mq_attr = mq_attr {
        mq_flags: 0_i64,
        mq_maxmsg: 2_i64,
        mq_msgsize: 16_i64,
        mq_curmsgs: 0_i64,
        __pad: [0; 4],
    };
    (*libcc2rs::LazyStatic::get(&raw mut queue_12)) = libc::mq_open(
        (name.as_mut_ptr()).cast_const() as *const i8,
        ((::libc::O_CREAT) | (::libc::O_RDWR)) as i32,
        384,
        &mut attr as *mut mq_attr,
    );
    libc::sem_init(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut done_13)) as *mut ::libc::sem_t,
        0,
        0_u32,
    );
    let mut event: sigevent = sigevent {
        sigev_value: <sigval>::default(),
        sigev_signo: 0_i32,
        sigev_notify: (2_i32),
        _sigev_un: anon_0 {
            _tid: 0_i32,
            _sigev_thread: anon_1 {
                _function: Some(on_message_14 as unsafe fn(sigval)),
                _attribute: std::ptr::null_mut(),
            },
            _pad: [0; 6],
        },
    };
    event.sigev_value.sival_int = 42;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        mq_notify_11(
            *libcc2rs::LazyStatic::get(&raw mut queue_12),
            (&raw mut event as *mut sigevent).cast_const(),
        ),
    );
    mq_send_foreign(
        *libcc2rs::LazyStatic::get(&raw mut queue_12),
        (c"hello".as_ptr().cast_mut()).cast_const(),
        6_usize,
        0_u32,
    );
    libc::sem_wait(&raw mut (*libcc2rs::LazyStatic::get(&raw mut done_13)) as *mut ::libc::sem_t);
    let mut by_signal: sigevent = sigevent {
        sigev_value: <sigval>::default(),
        sigev_signo: 10,
        sigev_notify: (0_i32),
        _sigev_un: <anon_0>::default(),
    };
    by_signal.sigev_value.sival_int = 7;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        mq_notify_11(
            *libcc2rs::LazyStatic::get(&raw mut queue_12),
            (&raw mut by_signal as *mut sigevent).cast_const(),
        ),
    );
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        mq_notify_11(
            *libcc2rs::LazyStatic::get(&raw mut queue_12),
            (&raw mut by_signal as *mut sigevent).cast_const(),
        ),
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EBUSY)) as i32,
    );
    mq_send_foreign(
        *libcc2rs::LazyStatic::get(&raw mut queue_12),
        (c"again".as_ptr().cast_mut()).cast_const(),
        6_usize,
        0_u32,
    );
    let mut info: siginfo_t_struct = <siginfo_t_struct>::default();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sigwaitinfo_8(
            (&raw mut set as *mut __sigset_t_struct).cast_const(),
            &mut info as *mut siginfo_t_struct,
        )) == (10)) as i32,
        info.si_value.sival_int,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        mq_notify_11(
            *libcc2rs::LazyStatic::get(&raw mut queue_12),
            std::ptr::null(),
        ),
    );
    mq_close_foreign(*libcc2rs::LazyStatic::get(&raw mut queue_12));
    mq_unlink_foreign((name.as_mut_ptr()).cast_const());
    return 0;
}
::libcc2rs::foreign_function_unsafe!(mq_receive_foreign = mq_receive(a0: i32 , a1: *mut libc::c_char , a2: usize , a3: *mut u32 , ) -> isize );
::libcc2rs::foreign_function_unsafe!(mq_send_foreign = mq_send(a0: i32 , a1: *const libc::c_char , a2: usize , a3: u32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(mq_close_foreign = mq_close(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(mq_unlink_foreign = mq_unlink(a0: *const libc::c_char , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_queue_event_9);
    libcc2rs::LazyStatic::get(&raw mut queue_12);
    libcc2rs::LazyStatic::get(&raw mut done_13);
}
