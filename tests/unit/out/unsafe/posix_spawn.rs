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
pub unsafe fn sigaddset_5(mut set: *mut __sigset_t_struct, mut sig: i32) -> i32 {
    if (((sig) < (1)) || ((sig) > (64)) || ((sig) == (32)) || ((sig) == (33))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*set).__val[(0) as usize] |= ((1_u64) << ((sig) - (1)));
    return 0;
}
pub unsafe fn sigismember_6(mut set: *const __sigset_t_struct, mut sig: i32) -> i32 {
    if (((sig) < (1)) || ((sig) > (64))) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    return (((((*set).__val[(0) as usize]) >> ((sig) - (1))) & (1_u64)) as i32);
}
pub unsafe fn pthread_sigmask_7(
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
pub unsafe fn sigprocmask_8(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = pthread_sigmask_7(how, set, old);
    if (error != 0) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    return 0;
}
pub unsafe fn sigaction_9(mut sig: i32, mut act: *const sigaction, mut old: *mut sigaction) -> i32 {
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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sched_param {
    pub sched_priority: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct posix_spawnattr_t_struct {
    pub __flags: i16,
    pub __pgrp: i32,
    pub __sd: __sigset_t_struct,
    pub __ss: __sigset_t_struct,
    pub __sp: sched_param,
    pub __policy: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __spawn_action {
    pub __kind: libc::c_char,
    pub __fd: i32,
    pub __new_fd: i32,
    pub __path: *mut libc::c_char,
    pub __flags: i32,
    pub __mode: u32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct posix_spawn_file_actions_t_struct {
    pub __allocated: i32,
    pub __used: i32,
    pub __actions: *mut __spawn_action,
}
pub unsafe fn posix_spawnattr_init_10(mut attr: *mut posix_spawnattr_t_struct) -> i32 {
    (*attr).__flags = 0_i16;
    (*attr).__pgrp = 0;
    sigemptyset_4((&mut (*attr).__sd as *mut __sigset_t_struct));
    sigemptyset_4((&mut (*attr).__ss as *mut __sigset_t_struct));
    (*attr).__sp.sched_priority = 0;
    (*attr).__policy = 0;
    return 0;
}
pub unsafe fn posix_spawnattr_destroy_11(mut attr: *mut posix_spawnattr_t_struct) -> i32 {
    return 0;
}
pub unsafe fn posix_spawnattr_setsigdefault_12(
    mut attr: *mut posix_spawnattr_t_struct,
    mut set: *const __sigset_t_struct,
) -> i32 {
    (*attr).__sd = (*set);
    return 0;
}
pub unsafe fn posix_spawnattr_getflags_13(
    mut attr: *const posix_spawnattr_t_struct,
    mut flags: *mut i16,
) -> i32 {
    (*flags) = (*attr).__flags;
    return 0;
}
pub unsafe fn posix_spawnattr_setflags_14(
    mut attr: *mut posix_spawnattr_t_struct,
    mut flags: i16,
) -> i32 {
    if (((flags as i32) & (!255)) != 0) {
        return libc::EINVAL;
    }
    (*attr).__flags = flags;
    return 0;
}
pub unsafe fn posix_spawnattr_setpgroup_15(
    mut attr: *mut posix_spawnattr_t_struct,
    mut group: i32,
) -> i32 {
    (*attr).__pgrp = group;
    return 0;
}
pub unsafe fn posix_spawn_file_actions_init_16(
    mut actions: *mut posix_spawn_file_actions_t_struct,
) -> i32 {
    (*actions).__allocated = 0;
    (*actions).__used = 0;
    (*actions).__actions = std::ptr::null_mut();
    return 0;
}
pub unsafe fn posix_spawn_file_actions_destroy_17(
    mut actions: *mut posix_spawn_file_actions_t_struct,
) -> i32 {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((*actions).__used)) {
            'for_body: {
                c_free(
                    ((*(*actions).__actions.offset((i) as isize)).__path as *mut ::libc::c_void),
                );
            }
            i.prefix_inc();
        }
    }
    c_free(((*actions).__actions as *mut ::libc::c_void));
    return 0;
}
pub unsafe fn __cpp2rust_add_action_18(
    mut actions: *mut posix_spawn_file_actions_t_struct,
    mut kind: libc::c_char,
    mut fd: i32,
    mut new_fd: i32,
    mut path: *const libc::c_char,
    mut flags: i32,
    mut mode: u32,
) -> i32 {
    if (((fd) < (0)) || ((new_fd) < (0))) {
        return libc::EBADF;
    }
    if (((*actions).__used) == ((*actions).__allocated)) {
        let mut count: i32 = (((*actions).__allocated) + (8));
        let mut larger: *mut __spawn_action =
            ((c_calloc((count as usize), (::std::mem::size_of::<__spawn_action>())))
                as *mut __spawn_action);
        if !(!(larger).is_null()) {
            return libc::ENOMEM;
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*actions).__used)) {
                'for_body: {
                    (*larger.offset((i) as isize)) = (*(*actions).__actions.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
        c_free(((*actions).__actions as *mut ::libc::c_void));
        (*actions).__actions = larger;
        (*actions).__allocated = count;
    }
    let mut copy: *mut libc::c_char = std::ptr::null_mut();
    if !(path).is_null() {
        copy = c_strdup((path));
        if !(!(copy).is_null()) {
            return libc::ENOMEM;
        }
    }
    let mut action: *mut __spawn_action = (&mut (*(*actions)
        .__actions
        .offset(((*actions).__used.postfix_inc()) as isize))
        as *mut __spawn_action);
    (*action).__kind = kind;
    (*action).__fd = fd;
    (*action).__new_fd = new_fd;
    (*action).__path = copy;
    (*action).__flags = flags;
    (*action).__mode = mode;
    return 0;
}
pub unsafe fn posix_spawn_file_actions_addopen_19(
    mut actions: *mut posix_spawn_file_actions_t_struct,
    mut fd: i32,
    mut path: *const libc::c_char,
    mut flags: i32,
    mut mode: u32,
) -> i32 {
    return __cpp2rust_add_action_18(
        actions,
        (('o' as i32) as libc::c_char),
        fd,
        0,
        path,
        flags,
        mode,
    );
}
pub unsafe fn posix_spawn_file_actions_addclose_20(
    mut actions: *mut posix_spawn_file_actions_t_struct,
    mut fd: i32,
) -> i32 {
    return __cpp2rust_add_action_18(
        actions,
        (('c' as i32) as libc::c_char),
        fd,
        0,
        std::ptr::null(),
        0,
        0_u32,
    );
}
pub unsafe fn posix_spawn_file_actions_adddup2_21(
    mut actions: *mut posix_spawn_file_actions_t_struct,
    mut fd: i32,
    mut new_fd: i32,
) -> i32 {
    return __cpp2rust_add_action_18(
        actions,
        (('d' as i32) as libc::c_char),
        fd,
        new_fd,
        std::ptr::null(),
        0,
        0_u32,
    );
}
pub unsafe fn posix_spawn_file_actions_addchdir_np_22(
    mut actions: *mut posix_spawn_file_actions_t_struct,
    mut path: *const libc::c_char,
) -> i32 {
    return __cpp2rust_add_action_18(
        actions,
        (('C' as i32) as libc::c_char),
        0,
        0,
        path,
        0,
        0_u32,
    );
}
pub unsafe fn __cpp2rust_do_action_23(
    mut action: *const __spawn_action,
    mut status_fd: *mut i32,
) -> i32 {
    let mut used: i32 = if (((*action).__kind as i32) == ('d' as i32)) {
        (*action).__new_fd
    } else {
        (*action).__fd
    };
    if (((used) == (*status_fd))
        && (((*action).__kind as i32) != ('f' as i32))
        && (((*action).__kind as i32) != ('C' as i32)))
    {
        let mut moved: i32 = libc::fcntl((*status_fd) as i32, 1030 as i32, ((used) + (1)));
        if ((moved) < (0)) {
            return 0;
        }
        libc::close((*status_fd));
        (*status_fd) = moved;
    }
    'switch: {
        match { ((*action).__kind as i32) } {
            __v if __v == ('o' as i32) => {
                libc::close(((*action).__fd));
                let mut fd: i32 = libc::open(
                    ((*action).__path).cast_const() as *const i8,
                    (*action).__flags as i32,
                    ((*action).__mode),
                );
                if ((fd) < (0)) {
                    return 0;
                }
                if ((fd) != ((*action).__fd)) {
                    if ((libc::dup2((fd), ((*action).__fd))) < (0)) {
                        return 0;
                    }
                    libc::close((fd));
                }
                return 1;
            }
            __v if __v == ('c' as i32) => {
                libc::close(((*action).__fd));
                return 1;
            }
            __v if __v == ('d' as i32) => {
                if (((*action).__fd) == ((*action).__new_fd)) {
                    let mut flags: i32 = libc::fcntl((*action).__fd as i32, 1 as i32);
                    return ((((flags) >= (0))
                        && ((libc::fcntl((*action).__fd as i32, 2 as i32, ((flags) & (!1))))
                            == (0))) as i32);
                }
                return (((libc::dup2(((*action).__fd), ((*action).__new_fd))) >= (0)) as i32);
            }
            __v if __v == ('C' as i32) => {
                return (((libc::chdir((((*action).__path).cast_const()))) == (0)) as i32);
            }
            __v if __v == ('f' as i32) => {
                return (((fchdir_foreign((*action).__fd)) == (0)) as i32);
            }
            _ => {
                let mut limit: i64 = libc::sysconf((4_i32));
                if (((limit) < (0_i64)) || ((limit) > (65536_i64))) {
                    limit = 65536_i64;
                }
                {
                    let mut fd: i32 = (*action).__fd;
                    'loop_: while ((fd as i64) < (limit)) {
                        'for_body: {
                            if ((fd) != (*status_fd)) {
                                libc::close((fd));
                            }
                        }
                        fd.prefix_inc();
                    }
                }
                return 1;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_spawn_child_24(
    mut status_fd: i32,
    mut file: *const libc::c_char,
    mut actions: *const posix_spawn_file_actions_t_struct,
    mut attr: *const posix_spawnattr_t_struct,
    mut argv: *const *mut libc::c_char,
    mut env: *const *mut libc::c_char,
    mut search: i32,
) {
    let mut flags: i32 = if !(attr).is_null() {
        ((*attr).__flags as i32)
    } else {
        0
    };
    let mut is_ready: i32 = 1;
    let mut mask: __sigset_t_struct = <__sigset_t_struct>::default();
    sigprocmask_8(0, std::ptr::null(), (&mut mask as *mut __sigset_t_struct));
    {
        let mut sig: i32 = 1;
        'loop_: while ((sig) < (65)) {
            'for_body: {
                if (((sig) == (9)) || ((sig) == (19)) || ((sig) == (32)) || ((sig) == (33))) {
                    break 'for_body;
                }
                let mut action: sigaction = <sigaction>::default();
                if ((((flags) & (4)) != 0)
                    && (sigismember_6((&(*attr).__sd as *const __sigset_t_struct), sig) != 0))
                {
                    libcc2rs::set_signal_handler_unsafe(
                        (sig),
                        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(0 as usize)),
                    );
                } else if (((sigaction_9(sig, std::ptr::null(), (&mut action as *mut sigaction)))
                    == (0))
                    && ((action.__sigaction_handler.sa_handler)
                        != (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize))))
                {
                    libcc2rs::set_signal_handler_unsafe(
                        (sig),
                        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(0 as usize)),
                    );
                }
            }
            sig.prefix_inc();
        }
    }
    if (((flags) & (32)) != 0) {
        is_ready = ((({
            let ___policy: i32 = (*attr).__policy;
            let ___param: *const sched_param = (&(*attr).__sp as *const sched_param);
            sched_setscheduler_foreign(0, ___policy, ___param)
        }) >= (0)) as i32);
    } else if (((flags) & (16)) != 0) {
        is_ready =
            (((sched_setparam_foreign(0, (&(*attr).__sp as *const sched_param))) == (0)) as i32);
    }
    if ((is_ready != 0) && (((flags) & (128)) != 0)) {
        is_ready = (((setsid_foreign()) >= (0)) as i32);
    }
    if ((is_ready != 0) && (((flags) & (2)) != 0)) {
        is_ready = (((setpgid_foreign(0, (*attr).__pgrp)) == (0)) as i32);
    }
    if ((is_ready != 0) && (((flags) & (1)) != 0)) {
        is_ready = ((((seteuid_foreign(libc::getuid())) == (0))
            && ((setegid_foreign(libc::getgid())) == (0))) as i32);
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((is_ready != 0) && (!(actions).is_null()) && ((i) < ((*actions).__used))) {
            'for_body: {
                is_ready = __cpp2rust_do_action_23(
                    (&mut (*(*actions).__actions.offset((i) as isize)) as *mut __spawn_action)
                        .cast_const(),
                    (&mut status_fd as *mut i32),
                );
            }
            i.prefix_inc();
        }
    }
    if (is_ready != 0) {
        if (((flags) & (8)) != 0) {
            mask = (*attr).__ss;
        }
        sigprocmask_8(
            2,
            (&mut mask as *mut __sigset_t_struct).cast_const(),
            std::ptr::null_mut(),
        );
        if (search != 0) {
            libc::execvpe(
                (file),
                (argv).cast(),
                (if !(env).is_null() {
                    env
                } else {
                    ((*libcc2rs::environ_unsafe()) as *const *mut libc::c_char)
                })
                .cast(),
            );
        } else {
            libc::execve(
                (file),
                (argv).cast(),
                (if !(env).is_null() {
                    env
                } else {
                    ((*libcc2rs::environ_unsafe()) as *const *mut libc::c_char)
                })
                .cast(),
            );
        }
    }
    let mut error: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    if ((libc::write(
        (status_fd),
        ((&mut error as *mut i32) as *const ::libc::c_void),
        (::std::mem::size_of::<i32>()),
    )) < (0_isize))
    {
        libcc2rs::cpp2rust_quick_exit((126));
    }
    libcc2rs::cpp2rust_quick_exit((127));
}
pub unsafe fn __cpp2rust_spawn_25(
    mut pid: *mut i32,
    mut file: *const libc::c_char,
    mut actions: *const posix_spawn_file_actions_t_struct,
    mut attr: *const posix_spawnattr_t_struct,
    mut argv: *const *mut libc::c_char,
    mut env: *const *mut libc::c_char,
    mut search: i32,
) -> i32 {
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    let mut status: [i32; 2] = [0_i32; 2];
    if ((libc::pipe2(status.as_mut_ptr() as *mut i32, ::libc::O_CLOEXEC as i32)) != (0)) {
        let mut error: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
        (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
        return error;
    }
    let mut child: i32 = fork_foreign();
    let mut error: i32 = 0;
    if ((child) == (0)) {
        libc::close((status[(0) as usize]));
        __cpp2rust_spawn_child_24(status[(1) as usize], file, actions, attr, argv, env, search);
    } else if ((child) < (0)) {
        error = (*libcc2rs::cpp2rust_errno_unsafe());
    }
    libc::close((status[(1) as usize]));
    if ((child) > (0)) {
        let mut size: isize = 0_isize;
        let mut __do_while = true;
        'loop_: while __do_while
            || (((size) < (0_isize)) && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINTR)))
        {
            __do_while = false;
            size = libc::read(
                (status[(0) as usize]),
                ((&mut error as *mut i32) as *mut ::libc::c_void),
                (::std::mem::size_of::<i32>()),
            );
        }
        if ((size) == (::std::mem::size_of::<i32>() as isize)) {
            'loop_: while (((libc::waitpid(
                child as i32,
                std::ptr::null_mut() as *mut i32,
                0 as i32,
            )) < (0))
                && ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINTR)))
            {}
        } else {
            error = 0;
            if !(pid).is_null() {
                (*pid) = child;
            }
        }
    }
    libc::close((status[(0) as usize]));
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    return error;
}
pub unsafe fn posix_spawn_26(
    mut pid: *mut i32,
    mut path: *const libc::c_char,
    mut actions: *const posix_spawn_file_actions_t_struct,
    mut attr: *const posix_spawnattr_t_struct,
    mut argv: *const *mut libc::c_char,
    mut env: *const *mut libc::c_char,
) -> i32 {
    return __cpp2rust_spawn_25(pid, path, actions, attr, argv, env, 0);
}
pub unsafe fn posix_spawnp_27(
    mut pid: *mut i32,
    mut file: *const libc::c_char,
    mut actions: *const posix_spawn_file_actions_t_struct,
    mut attr: *const posix_spawnattr_t_struct,
    mut argv: *const *mut libc::c_char,
    mut env: *const *mut libc::c_char,
) -> i32 {
    return __cpp2rust_spawn_25(pid, file, actions, attr, argv, env, 1);
}
pub unsafe fn finish_28(mut p: i32) -> i32 {
    let mut status: i32 = 0_i32;
    libc::waitpid(p as i32, (&mut status as *mut i32) as *mut i32, 0 as i32);
    return if (((status) & (127)) == (0)) {
        (((status) & (65280)) >> (8))
    } else {
        -((status) & (127))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::setvbuf((c_stdout()), (std::ptr::null_mut()), (2), (0_usize));
    let mut p: i32 = 0_i32;
    let mut a1: [*mut libc::c_char; 4] = [
        c"sh".as_ptr().cast_mut(),
        c"-c".as_ptr().cast_mut(),
        c"echo hello $X; exit 3".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    let mut env: [*mut libc::c_char; 3] = [
        c"X=from-env".as_ptr().cast_mut(),
        c"PATH=/bin:/usr/bin".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    let mut r: i32 = posix_spawn_26(
        (&mut p as *mut i32),
        (c"/bin/sh".as_ptr().cast_mut()).cast_const(),
        std::ptr::null(),
        std::ptr::null(),
        (a1.as_mut_ptr()).cast_const(),
        (env.as_mut_ptr()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (finish_28(p)),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
    );
    r = posix_spawn_26(
        (&mut p as *mut i32),
        (c"/nonexistent/file".as_ptr().cast_mut()).cast_const(),
        std::ptr::null(),
        std::ptr::null(),
        (a1.as_mut_ptr()).cast_const(),
        (env.as_mut_ptr()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (libc::ENOENT)) as i32),
    );
    r = posix_spawnp_27(
        (&mut p as *mut i32),
        (c"no-such-command-here".as_ptr().cast_mut()).cast_const(),
        std::ptr::null(),
        std::ptr::null(),
        (a1.as_mut_ptr()).cast_const(),
        (*libcc2rs::environ_unsafe()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (libc::ENOENT)) as i32),
    );
    let mut a2: [*mut libc::c_char; 2] = [c"cat".as_ptr().cast_mut(), std::ptr::null_mut()];
    let mut in_: [i32; 2] = [0_i32; 2];
    let mut out: [i32; 2] = [0_i32; 2];
    libc::pipe2(in_.as_mut_ptr() as *mut i32, ::libc::O_CLOEXEC as i32);
    libc::pipe2(out.as_mut_ptr() as *mut i32, ::libc::O_CLOEXEC as i32);
    let mut f: posix_spawn_file_actions_t_struct = <posix_spawn_file_actions_t_struct>::default();
    posix_spawn_file_actions_init_16((&mut f as *mut posix_spawn_file_actions_t_struct));
    posix_spawn_file_actions_adddup2_21(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        in_[(0) as usize],
        0,
    );
    posix_spawn_file_actions_adddup2_21(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        out[(1) as usize],
        1,
    );
    posix_spawn_file_actions_addclose_20(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        in_[(1) as usize],
    );
    posix_spawn_file_actions_addopen_19(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        2,
        (c"/dev/null".as_ptr().cast_mut()).cast_const(),
        ::libc::O_WRONLY,
        0_u32,
    );
    r = posix_spawnp_27(
        (&mut p as *mut i32),
        (c"cat".as_ptr().cast_mut()).cast_const(),
        (&mut f as *mut posix_spawn_file_actions_t_struct).cast_const(),
        std::ptr::null(),
        (a2.as_mut_ptr()).cast_const(),
        (*libcc2rs::environ_unsafe()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
    );
    libc::close((in_[(0) as usize]));
    libc::close((out[(1) as usize]));
    libc::write(
        (in_[(1) as usize]),
        (c"through cat".as_ptr().cast_mut() as *const ::libc::c_void),
        (11_usize),
    );
    libc::close((in_[(1) as usize]));
    let mut b: [libc::c_char; 32] = [(0 as libc::c_char); 32];
    let mut n: isize = libc::read(
        (out[(0) as usize]),
        (b.as_mut_ptr() as *mut ::libc::c_void),
        (::std::mem::size_of::<[libc::c_char; 32]>()),
    );
    libc::printf(
        (c"%zd %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (n),
        (b.as_mut_ptr()),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (finish_28(p)),
    );
    libc::close((out[(0) as usize]));
    posix_spawn_file_actions_destroy_17((&mut f as *mut posix_spawn_file_actions_t_struct));
    let mut at: posix_spawnattr_t_struct = <posix_spawnattr_t_struct>::default();
    posix_spawnattr_init_10((&mut at as *mut posix_spawnattr_t_struct));
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_4((&mut set as *mut __sigset_t_struct));
    sigaddset_5((&mut set as *mut __sigset_t_struct), 15);
    libcc2rs::set_signal_handler_unsafe(
        (15),
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize)),
    );
    posix_spawnattr_setsigdefault_12(
        (&mut at as *mut posix_spawnattr_t_struct),
        (&mut set as *mut __sigset_t_struct).cast_const(),
    );
    posix_spawnattr_setpgroup_15((&mut at as *mut posix_spawnattr_t_struct), 0);
    r = posix_spawnattr_setflags_14(
        (&mut at as *mut posix_spawnattr_t_struct),
        (((4) | (2)) as i16),
    );
    let mut flags: i16 = 0_i16;
    posix_spawnattr_getflags_13(
        (&mut at as *mut posix_spawnattr_t_struct).cast_const(),
        (&mut flags as *mut i16),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (flags as i32),
    );
    let mut a3: [*mut libc::c_char; 4] = [
        c"sh".as_ptr().cast_mut(),
        c"-c".as_ptr().cast_mut(),
        c"kill -TERM $$; exit 4".as_ptr().cast_mut(),
        std::ptr::null_mut(),
    ];
    posix_spawn_26(
        (&mut p as *mut i32),
        (c"/bin/sh".as_ptr().cast_mut()).cast_const(),
        std::ptr::null(),
        (&mut at as *mut posix_spawnattr_t_struct).cast_const(),
        (a3.as_mut_ptr()).cast_const(),
        (*libcc2rs::environ_unsafe()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((finish_28(p)) == (-15_i32)) as i32),
    );
    posix_spawn_26(
        (&mut p as *mut i32),
        (c"/bin/sh".as_ptr().cast_mut()).cast_const(),
        std::ptr::null(),
        std::ptr::null(),
        (a3.as_mut_ptr()).cast_const(),
        (*libcc2rs::environ_unsafe()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (finish_28(p)),
    );
    posix_spawnattr_destroy_11((&mut at as *mut posix_spawnattr_t_struct));
    posix_spawn_file_actions_init_16((&mut f as *mut posix_spawn_file_actions_t_struct));
    posix_spawn_file_actions_addchdir_np_22(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        (c"/".as_ptr().cast_mut()).cast_const(),
    );
    let mut a4: [*mut libc::c_char; 2] = [c"pwd".as_ptr().cast_mut(), std::ptr::null_mut()];
    posix_spawnp_27(
        (&mut p as *mut i32),
        (c"pwd".as_ptr().cast_mut()).cast_const(),
        (&mut f as *mut posix_spawn_file_actions_t_struct).cast_const(),
        std::ptr::null(),
        (a4.as_mut_ptr()).cast_const(),
        (*libcc2rs::environ_unsafe()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (finish_28(p)),
    );
    posix_spawn_file_actions_addopen_19(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        0,
        (c"/nonexistent".as_ptr().cast_mut()).cast_const(),
        ::libc::O_RDONLY,
        0_u32,
    );
    r = posix_spawnp_27(
        (&mut p as *mut i32),
        (c"pwd".as_ptr().cast_mut()).cast_const(),
        (&mut f as *mut posix_spawn_file_actions_t_struct).cast_const(),
        std::ptr::null(),
        (a4.as_mut_ptr()).cast_const(),
        (*libcc2rs::environ_unsafe()).cast_const(),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (libc::ENOENT)) as i32),
    );
    r = posix_spawn_file_actions_addclose_20(
        (&mut f as *mut posix_spawn_file_actions_t_struct),
        -1_i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((r) == (libc::EBADF)) as i32),
    );
    posix_spawn_file_actions_destroy_17((&mut f as *mut posix_spawn_file_actions_t_struct));
    return 0;
}
::libcc2rs::foreign_function_unsafe!(fchdir_foreign = fchdir(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(sched_setscheduler_foreign = sched_setscheduler(a0: i32 , a1: i32 , a2: *const sched_param , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(sched_setparam_foreign = sched_setparam(a0: i32 , a1: *const sched_param , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setsid_foreign = setsid() -> i32 );
::libcc2rs::foreign_function_unsafe!(setpgid_foreign = setpgid(a0: i32 , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(seteuid_foreign = seteuid(a0: ::libc::uid_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(setegid_foreign = setegid(a0: u32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(fork_foreign = fork() -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_actions_1);
}
