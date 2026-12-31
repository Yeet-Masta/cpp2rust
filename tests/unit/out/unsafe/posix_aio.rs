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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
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
pub unsafe fn sigqueue_7(mut pid: i32, mut sig: i32, value: sigval) -> i32 {
    return libcc2rs::queue_signal((pid), (sig), (value.sival_ptr as u64));
}
pub unsafe fn sigaction_8(mut sig: i32, mut act: *const sigaction, mut old: *mut sigaction) -> i32 {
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __cpp2rust_notification {
    pub __function: Option<unsafe fn(sigval)>,
    pub __value: sigval,
}
pub unsafe fn __cpp2rust_run_notification_9(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut notification: __cpp2rust_notification = (*(arg as *mut __cpp2rust_notification));
    c_free((arg));
    ({
        let _arg0: sigval = notification.__value;
        (notification.__function).unwrap()(_arg0)
    });
    return std::ptr::null_mut();
}
pub unsafe fn __cpp2rust_notify_10(mut event: *const sigevent) {
    if (((*event).sigev_notify) == (0_i32)) {
        ({
            let _sig: i32 = (*event).sigev_signo;
            let _value: sigval = (*event).sigev_value;
            sigqueue_7(libc::getpid(), _sig, _value)
        });
    } else if (((*event).sigev_notify) == (2_i32)) {
        let mut notification: *mut __cpp2rust_notification =
            ((c_malloc((::std::mem::size_of::<__cpp2rust_notification>())))
                as *mut __cpp2rust_notification);
        ((*notification).__function) = ((*event)._sigev_un._sigev_thread._function);
        (*notification).__value = (*event).sigev_value;
        let mut thread: u64 = 0_u64;
        libcc2rs::c_pthread_create_unsafe(
            (&mut thread as *mut u64),
            (std::ptr::null()),
            (Some(
                __cpp2rust_run_notification_9
                    as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void,
            )),
            (notification as *mut ::libc::c_void),
        );
        libc::pthread_detach((thread));
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct aiocb {
    pub aio_fildes: i32,
    pub aio_lio_opcode: i32,
    pub aio_reqprio: i32,
    pub aio_buf: *mut ::libc::c_void,
    pub aio_nbytes: usize,
    pub aio_sigevent: sigevent,
    pub __error_code: i32,
    pub __return_value: isize,
    pub aio_offset: i64,
}
pub type anon_11 = u32;
pub const anon_11_LIO_READ: anon_11 = 0;
pub const anon_11_LIO_WRITE: anon_11 = 1;
pub const anon_11_LIO_NOP: anon_11 = 2;
pub type anon_12 = u32;
pub const anon_12_LIO_WAIT: anon_12 = 0;
pub const anon_12_LIO_NOWAIT: anon_12 = 1;
pub unsafe fn __cpp2rust_aio_end_13(mut cb: *mut aiocb, mut result: isize) -> i32 {
    (*cb).__return_value = result;
    (*cb).__error_code = if ((result) < (0_isize)) {
        (*libcc2rs::cpp2rust_errno_unsafe())
    } else {
        0
    };
    __cpp2rust_notify_10((&mut (*cb).aio_sigevent as *mut sigevent).cast_const());
    return 0;
}
pub unsafe fn aio_read_14(mut cb: *mut aiocb) -> i32 {
    let mut n: isize = libc::pread(
        (*cb).aio_fildes as i32,
        ((*cb).aio_buf as *mut ::libc::c_void) as *mut ::libc::c_void,
        (*cb).aio_nbytes as usize,
        ((*cb).aio_offset as ::libc::off_t) as i64,
    );
    if (((n) < (0_isize)) && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ESPIPE))) {
        n = libc::read(
            ((*cb).aio_fildes),
            ((*cb).aio_buf as *mut ::libc::c_void),
            ((*cb).aio_nbytes),
        );
    }
    return __cpp2rust_aio_end_13(cb, n);
}
pub unsafe fn aio_write_15(mut cb: *mut aiocb) -> i32 {
    let mut n: isize = libc::pwrite(
        (*cb).aio_fildes as i32,
        ((*cb).aio_buf as *const ::libc::c_void) as *const ::libc::c_void,
        (*cb).aio_nbytes as usize,
        ((*cb).aio_offset as ::libc::off_t) as i64,
    );
    if (((n) < (0_isize)) && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ESPIPE))) {
        n = libc::write(
            ((*cb).aio_fildes),
            ((*cb).aio_buf as *const ::libc::c_void),
            ((*cb).aio_nbytes),
        );
    }
    return __cpp2rust_aio_end_13(cb, n);
}
pub unsafe fn aio_error_16(mut cb: *const aiocb) -> i32 {
    return (*cb).__error_code;
}
pub unsafe fn aio_return_17(mut cb: *mut aiocb) -> isize {
    return (*cb).__return_value;
}
pub unsafe fn aio_suspend_18(
    mut list: *const *const aiocb,
    mut count: i32,
    mut time: *const ::libc::timespec,
) -> i32 {
    return 0;
}
pub unsafe fn lio_listio_19(
    mut mode: i32,
    mut list: *const *mut aiocb,
    mut count: i32,
    mut event: *mut sigevent,
) -> i32 {
    if (((mode) != (anon_12_LIO_WAIT as i32)) && ((mode) != (anon_12_LIO_NOWAIT as i32))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    let mut failed: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (count)) {
            'for_body: {
                let mut cb: *mut aiocb = (*list.offset((i) as isize));
                if ((!(!(cb).is_null())) || (((*cb).aio_lio_opcode) == (anon_11_LIO_NOP as i32))) {
                    break 'for_body;
                }
                if (((*cb).aio_lio_opcode) == (anon_11_LIO_READ as i32)) {
                    aio_read_14(cb);
                } else {
                    aio_write_15(cb);
                }
                failed |= (*cb).__error_code;
            }
            i.prefix_inc();
        }
    }
    if ((mode) == (anon_12_LIO_NOWAIT as i32)) {
        if !(event).is_null() {
            __cpp2rust_notify_10((event).cast_const());
        }
    } else if (failed != 0) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EIO;
        return -1_i32;
    }
    return 0;
}
pub static mut got_20: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn h_21(mut s: i32, mut i: *mut siginfo_t_struct, mut c: *mut ::libc::c_void) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut got_20)),
        (*i).si_value.sival_int,
    );
}
pub static mut done_22: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn f_23(mut v: sigval) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut done_22)),
        v.sival_int,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut name: [libc::c_char; 25] = std::mem::transmute(*b"/tmp/cpp2rust-aio-XXXXXX\0");
    let mut fd: i32 = libc::mkstemp((name.as_mut_ptr()));
    libc::unlink(((name.as_mut_ptr()).cast_const()));
    let mut a: aiocb = <aiocb>::default();
    {
        let mut __tmp_0 = { ((&mut a as *mut aiocb) as *mut ::libc::c_void) };
        let byte_0 = (__tmp_0) as *mut u8;
        for offset in 0..(::std::mem::size_of::<aiocb>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_0)
    };
    let mut text: [libc::c_char; 11] = std::mem::transmute(*b"0123456789\0");
    a.aio_fildes = fd;
    a.aio_buf = (text.as_mut_ptr() as *mut ::libc::c_void);
    a.aio_nbytes = 10_usize;
    a.aio_offset = 3_i64;
    a.aio_sigevent.sigev_notify = (1_i32);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (aio_write_15((&mut a as *mut aiocb))),
    );
    let mut list: [*const aiocb; 1] = [(&mut a as *mut aiocb).cast_const()];
    'loop_: while ((aio_error_16((&mut a as *mut aiocb).cast_const())) == (libc::EINPROGRESS)) {
        aio_suspend_18((list.as_mut_ptr()).cast_const(), 1, std::ptr::null());
    }
    libc::printf(
        (c"%d %zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (aio_error_16((&mut a as *mut aiocb).cast_const())),
        (aio_return_17((&mut a as *mut aiocb))),
    );
    let mut s: sigaction = sigaction {
        __sigaction_handler: anon_2 { sa_handler: None },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 0_i32,
        sa_restorer: None,
    };
    (s.__sigaction_handler.sa_sigaction) =
        Some(h_21 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void));
    s.sa_flags = 4;
    sigaction_8(
        10,
        (&mut s as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    let mut b: [libc::c_char; 5] = [(0 as libc::c_char); 5];
    a.aio_buf = (b.as_mut_ptr() as *mut ::libc::c_void);
    a.aio_nbytes = 4_usize;
    a.aio_offset = 5_i64;
    a.aio_sigevent.sigev_notify = (0_i32);
    a.aio_sigevent.sigev_signo = 10;
    a.aio_sigevent.sigev_value.sival_int = 77;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (aio_read_14((&mut a as *mut aiocb))),
    );
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut got_20)),
    ) != 0)
    {
        libc::usleep((1000_u32));
    }
    libc::printf(
        (c"%d %zd %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut got_20)))),
        (aio_return_17((&mut a as *mut aiocb))),
        (b.as_mut_ptr()),
    );
    a.aio_sigevent.sigev_notify = (2_i32);
    (a.aio_sigevent._sigev_un._sigev_thread._function) = Some(f_23 as unsafe fn(sigval));
    a.aio_sigevent._sigev_un._sigev_thread._attribute = std::ptr::null_mut();
    a.aio_sigevent.sigev_value.sival_int = 78;
    aio_read_14((&mut a as *mut aiocb));
    'loop_: while !(::libcc2rs::volatile_load_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut done_22)),
    ) != 0)
    {
        libc::usleep((1000_u32));
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut done_22)))),
    );
    let mut c: [[libc::c_char; 3]; 2] = [[(0 as libc::c_char); 3], [0; 3]];
    let mut x: [aiocb; 2] = [<aiocb>::default(); 2];
    {
        let mut __tmp_1 = { (x.as_mut_ptr() as *mut ::libc::c_void) };
        let byte_0 = (__tmp_1) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[aiocb; 2]>()) {
            *byte_0.offset(offset as isize) = (0) as u8;
        }
        (__tmp_1)
    };
    let mut l: [*mut aiocb; 3] = [
        (&mut x[(0) as usize] as *mut aiocb),
        std::ptr::null_mut(),
        (&mut x[(1) as usize] as *mut aiocb),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                x[(i) as usize].aio_fildes = fd;
                x[(i) as usize].aio_buf = (c[(i) as usize].as_mut_ptr() as *mut ::libc::c_void);
                x[(i) as usize].aio_nbytes = 2_usize;
                x[(i) as usize].aio_offset = (((3) + ((4) * (i))) as i64);
                x[(i) as usize].aio_lio_opcode = (anon_11_LIO_READ as i32);
                x[(i) as usize].aio_sigevent.sigev_notify = (1_i32);
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (lio_listio_19(
            (anon_12_LIO_WAIT as i32),
            (l.as_mut_ptr()).cast_const(),
            3,
            std::ptr::null_mut(),
        )),
    );
    libc::printf(
        (c"%s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c[(0) as usize].as_mut_ptr()),
        (c[(1) as usize].as_mut_ptr()),
    );
    x[(0) as usize].aio_fildes = 900;
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (lio_listio_19(
            (anon_12_LIO_WAIT as i32),
            (l.as_mut_ptr()).cast_const(),
            3,
            std::ptr::null_mut(),
        )),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((aio_error_16((&mut x[(0) as usize] as *mut aiocb).cast_const())) == (libc::EBADF))
            as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_3);
    libcc2rs::LazyStatic::get(&raw mut got_20);
    libcc2rs::LazyStatic::get(&raw mut done_22);
}
