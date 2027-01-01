#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_scandirat_0(
    mut fd: i32,
    mut name: *const libc::c_char,
    mut list: *mut *mut *mut ::libc::dirent,
    mut filter: Option<unsafe fn(*const ::libc::dirent) -> i32>,
    mut compare: Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
) -> i32 {
    let mut dir: i32 = libc::openat(
        fd,
        name,
        589824,
        Box::<[VaArg]>::from([]).first().map_or(0, i32::get),
    );
    if (dir) < (0) {
        return -1_i32;
    }
    let mut path: [libc::c_char; 32] =
        std::mem::transmute(*b"/proc/self/fd/\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0");
    let mut end: i32 = 14;
    {
        let mut rest: i32 = dir;
        'loop_: while ((rest) != (0)) || ((end) == (14)) {
            'for_body: {
                end.prefix_inc();
            }
            rest /= 10;
        }
    }
    path[(end) as usize] = 0 as libc::c_char;
    {
        let mut rest: i32 = dir;
        'loop_: while (end) > (14) {
            'for_body: {
                path[(*end.prefix_dec()) as usize] =
                    (('0' as i32) + ((rest) % (10))) as libc::c_char;
            }
            rest /= 10;
        }
    }
    let mut count: i32 = libcc2rs::unsafe_dirent::scandir(
        (path.as_mut_ptr()).cast_const(),
        list,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*const ::libc::dirent) -> i32>,
        >(filter),
        std::mem::transmute::<
            Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
        >(compare),
    );
    libc::close(dir);
    return count;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __sigset_t_struct {
    pub __val: [u64; 16],
}
pub static mut __cpp2rust_error_print_progname_1: libcc2rs::LazyStatic<Option<unsafe fn()>> =
    libcc2rs::LazyStatic::new(|| unsafe { None });
pub static mut __cpp2rust_error_message_count_2: libcc2rs::LazyStatic<u32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_u32 });
pub static mut __cpp2rust_error_one_per_line_3: libcc2rs::LazyStatic<i32> =
    libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn __cpp2rust_error_message_4(
    mut status: i32,
    mut error_number: i32,
    mut format: *const libc::c_char,
    mut args: *const VaArg,
) {
    libcc2rs::unsafe_va::vfprintf(c_stderr(), format, args);
    (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_message_count_2)).prefix_inc();
    if (error_number) != (0) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            (c": %s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            libc::strerror(error_number),
        );
    }
    libc::fputc('\n' as i32, c_stderr());
    libc::fflush(c_stderr());
    if (status) != (0) {
        libcc2rs::cpp2rust_exit(status);
    }
}
pub unsafe fn error_5(
    mut status: i32,
    mut error_number: i32,
    mut format: *const libc::c_char,
    __args: Box<[VaArg]>,
) {
    libc::fflush(c_stdout());
    if !((*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_print_progname_1)).is_none()) {
        (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_print_progname_1)).unwrap()();
    } else {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            (c"%s: ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            *libcc2rs::program_name_unsafe(),
        );
    }
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    __cpp2rust_error_message_4(status, error_number, format, args);
}
pub unsafe fn error_at_line_6(
    mut status: i32,
    mut error_number: i32,
    mut file: *const libc::c_char,
    mut line: u32,
    mut format: *const libc::c_char,
    __args: Box<[VaArg]>,
) {
    if (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_one_per_line_3)) != 0 {
        if ((*libcc2rs::LazyStatic::get(&raw mut last_line_8)) == (line))
            && (((file) == (*libcc2rs::LazyStatic::get(&raw mut last_file_7)))
                || ((!((file).is_null()))
                    && (!((*libcc2rs::LazyStatic::get(&raw mut last_file_7)).is_null()))
                    && ((libc::strcmp(*libcc2rs::LazyStatic::get(&raw mut last_file_7), file))
                        == (0))))
        {
            return;
        }
        (*libcc2rs::LazyStatic::get(&raw mut last_file_7)) = file;
        (*libcc2rs::LazyStatic::get(&raw mut last_line_8)) = line;
    }
    libc::fflush(c_stdout());
    if !((*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_print_progname_1)).is_none()) {
        (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_print_progname_1)).unwrap()();
    } else {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            (c"%s:".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            *libcc2rs::program_name_unsafe(),
        );
    }
    if !((file).is_null()) {
        libc::fprintf(
            c_stderr() as *mut ::libc::FILE,
            (c"%s:%u: ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            file,
            line,
        );
    } else {
        libc::fputc(' ' as i32, c_stderr());
    }
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    __cpp2rust_error_message_4(status, error_number, format, args);
}
static mut last_file_7: libcc2rs::LazyStatic<*const libc::c_char> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null() });
static mut last_line_8: libcc2rs::LazyStatic<u32> = libcc2rs::LazyStatic::new(|| unsafe { 0_u32 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpu_set_t {
    pub __bits: [u64; 16],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn pthread_attr_setaffinity_np_9(
    mut attr: *mut ::libc::pthread_attr_t,
    mut size: usize,
    mut cpus: *const cpu_set_t,
) -> i32 {
    return libcc2rs::unsafe_attr::affinity(attr, (1) != 0, size, cpus as *mut ::libc::c_void);
}
pub unsafe fn pthread_attr_getaffinity_np_10(
    mut attr: *const ::libc::pthread_attr_t,
    mut size: usize,
    mut cpus: *mut cpu_set_t,
) -> i32 {
    return libcc2rs::unsafe_attr::affinity(
        attr as *mut ::libc::pthread_attr_t,
        (0) != 0,
        size,
        cpus as *mut ::libc::c_void,
    );
}
pub unsafe fn pthread_attr_setsigmask_np_11(
    mut attr: *mut ::libc::pthread_attr_t,
    mut mask: *const __sigset_t_struct,
) -> i32 {
    let mut bits: u64 = if !((mask).is_null()) {
        (*mask).__val[(0) as usize]
    } else {
        0_u64
    };
    libcc2rs::unsafe_attr::mask(
        attr,
        (1) != 0,
        ((!((mask).is_null())) as i32) != 0,
        &mut bits as *mut u64,
    );
    return 0;
}
pub unsafe fn pthread_attr_getsigmask_np_12(
    mut attr: *const ::libc::pthread_attr_t,
    mut mask: *mut __sigset_t_struct,
) -> i32 {
    let mut bits: u64 = 0_u64;
    let mut error: i32 = if libcc2rs::unsafe_attr::mask(
        attr as *mut ::libc::pthread_attr_t,
        (0) != 0,
        (0) != 0,
        &mut bits as *mut u64,
    ) != 0
    {
        0
    } else {
        -1_i32
    };
    (*mask) = <__sigset_t_struct>::default();
    (*mask).__val[(0) as usize] = bits;
    return error;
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
pub union anon_13 {
    pub sa_handler: Option<unsafe fn(i32)>,
    pub sa_sigaction: Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct sigaction {
    pub __sigaction_handler: anon_13,
    pub sa_mask: __sigset_t_struct,
    pub sa_flags: i32,
    pub sa_restorer: Option<unsafe fn()>,
}
pub static mut __cpp2rust_actions_14: libcc2rs::LazyStatic<
    [Option<unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void)>; 65],
> = libcc2rs::LazyStatic::new(|| unsafe { [None; 65] });
pub unsafe fn __cpp2rust_set_info_15(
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
pub unsafe fn __cpp2rust_handle_info_16(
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
    __cpp2rust_set_info_15(
        &mut info as *mut siginfo_t_struct,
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
    ((*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_14))[(sig) as usize]).unwrap()(
        sig,
        &mut info as *mut siginfo_t_struct,
        std::ptr::null_mut(),
    );
}
pub unsafe fn sigemptyset_17(mut set: *mut __sigset_t_struct) -> i32 {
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
pub unsafe fn sigaddset_18(mut set: *mut __sigset_t_struct, mut sig: i32) -> i32 {
    if ((sig) < (1)) || ((sig) > (64)) || ((sig) == (32)) || ((sig) == (33)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*set).__val[(0) as usize] |= (1_u64) << ((sig) - (1));
    return 0;
}
pub unsafe fn sigismember_19(mut set: *const __sigset_t_struct, mut sig: i32) -> i32 {
    if ((sig) < (1)) || ((sig) > (64)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    return ((((*set).__val[(0) as usize]) >> ((sig) - (1))) & (1_u64)) as i32;
}
pub unsafe fn pthread_sigmask_20(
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
        sigemptyset_17(old);
        (*old).__val[(0) as usize] = mask;
    }
    return error;
}
pub unsafe fn pthread_sigqueue_21(mut thread: u64, mut sig: i32, value: sigval) -> i32 {
    return libcc2rs::queue_thread_signal(thread, sig, value.sival_ptr as u64);
}
pub unsafe fn sigaction_22(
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
    if ((sig) > (0)) && ((sig) < (65)) {
        previous = (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_14))[(sig) as usize];
    }
    if (!(act).is_null()) && ((((*act).sa_flags) & (4)) != 0) {
        if ((sig) > (0)) && ((sig) < (65)) {
            (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_14))[(sig) as usize] =
                (*act).__sigaction_handler.sa_sigaction;
        }
        libcc2rs::set_siginfo_handler_unsafe(Some(
            __cpp2rust_handle_info_16 as unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64),
        ));
    } else if !(act).is_null() {
        handler = (*act).__sigaction_handler.sa_handler;
    }
    handler = libcc2rs::set_signal_action_unsafe(
        sig,
        (!((act).is_null())) as i32,
        handler,
        &mut flags as *mut i32,
        &mut mask as *mut u64,
        &mut error as *mut i32,
    );
    if error != 0 {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    if !(old).is_null() {
        (*old).sa_flags = flags;
        sigemptyset_17(&mut (*old).sa_mask as *mut __sigset_t_struct);
        (*old).sa_mask.__val[(0) as usize] = mask;
        if ((flags) & (4)) != 0 {
            ((*old).__sigaction_handler.sa_sigaction) = previous;
            return 0;
        }
        ((*old).__sigaction_handler.sa_handler) = handler;
    }
    return 0;
}
pub unsafe fn sysv_signal_23(
    mut sig: i32,
    mut handler: Option<unsafe fn(i32)>,
) -> Option<unsafe fn(i32)> {
    let mut action: sigaction = <sigaction>::default();
    let mut old: sigaction = <sigaction>::default();
    (action.__sigaction_handler.sa_handler) = handler;
    action.sa_flags = ((2147483648_u32) | (1073741824_u32)) as i32;
    sigemptyset_17(&mut action.sa_mask as *mut __sigset_t_struct);
    return if (sigaction_22(
        sig,
        (&raw mut action as *mut sigaction).cast_const(),
        &mut old as *mut sigaction,
    )) < (0)
    {
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize))
    } else {
        old.__sigaction_handler.sa_handler
    };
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
pub unsafe fn epoll_pwait_24(
    mut fd: i32,
    mut events: *mut epoll_event,
    mut size: i32,
    mut timeout: i32,
    mut set: *const __sigset_t_struct,
) -> i32 {
    return libcc2rs::wait_for_events(
        fd,
        events as *mut ::libc::c_void,
        size,
        if (timeout) < (0) {
            -1_i32 as i64
        } else {
            (timeout as i64) * (1000000_i64)
        },
        (((!((set).is_null())) as i32) != 0).then_some(if !((set).is_null()) {
            (*set).__val[(0) as usize]
        } else {
            0_u64
        }),
    );
}
pub unsafe fn epoll_pwait2_25(
    mut fd: i32,
    mut events: *mut epoll_event,
    mut size: i32,
    mut time: *const ::libc::timespec,
    mut set: *const __sigset_t_struct,
) -> i32 {
    return libcc2rs::wait_for_events(
        fd,
        events as *mut ::libc::c_void,
        size,
        if !((time).is_null()) {
            (((*time).tv_sec as i64) * (1000000000_i64)) + ((*time).tv_nsec)
        } else {
            -1_i32 as i64
        },
        (((!((set).is_null())) as i32) != 0).then_some(if !((set).is_null()) {
            (*set).__val[(0) as usize]
        } else {
            0_u64
        }),
    );
}
pub static mut count_26: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut value_27: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn once_28(mut sig: i32) {
    {
        let __p = &mut (*libcc2rs::LazyStatic::get(&raw mut count_26));
        let __a = sig;
        ::libcc2rs::volatile_update_unsafe(__p, |__v: i32| __v + __a);
    };
}
pub unsafe fn info_29(mut sig: i32, mut i: *mut siginfo_t_struct, mut c: *mut ::libc::c_void) {
    ::libcc2rs::volatile_store_unsafe(
        &mut (*libcc2rs::LazyStatic::get(&raw mut value_27)),
        (*i).si_value.sival_int,
    );
}
pub unsafe fn name_30() {
    libc::fputs((c"prog: ".as_ptr().cast_mut()).cast_const(), c_stderr());
}
pub unsafe fn dots_31(mut e: *const ::libc::dirent) -> i32 {
    return (((*e).d_name[(0) as usize] as i32) != ('.' as i32)) as i32;
}
pub unsafe fn masked_32(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut s: __sigset_t_struct = <__sigset_t_struct>::default();
    pthread_sigmask_20(0, std::ptr::null(), &mut s as *mut __sigset_t_struct);
    let mut c: cpu_set_t = <cpu_set_t>::default();
    {
        let ___cpusetsize: usize = ::std::mem::size_of::<cpu_set_t>();
        let ___cpuset: *mut cpu_set_t = &mut c as *mut cpu_set_t;
        sched_getaffinity_foreign(0, ___cpusetsize, ___cpuset)
    };
    (*(arg as *mut i32)) =
        ((sigismember_19((&raw mut s as *mut __sigset_t_struct).cast_const(), 12)) * (10))
            + (__sched_cpucount_foreign(
                ::std::mem::size_of::<cpu_set_t>(),
                (&raw mut c as *mut cpu_set_t).cast_const(),
            ));
    return 0 as *mut ::libc::c_void;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::dup2(1, 2);
    (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_print_progname_1)) =
        Some(name_30 as unsafe fn());
    error_5(
        0,
        0,
        (c"plain %d".as_ptr().cast_mut()).cast_const(),
        Box::new([(5).into()]),
    );
    error_5(
        0,
        libc::ENOENT,
        (c"with errno".as_ptr().cast_mut()).cast_const(),
        Box::new([]),
    );
    error_at_line_6(
        0,
        0,
        (c"file.c".as_ptr().cast_mut()).cast_const(),
        12_u32,
        (c"at %s".as_ptr().cast_mut()).cast_const(),
        Box::new([(c"line".as_ptr().cast_mut()).into()]),
    );
    (*libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_one_per_line_3)) = 1;
    error_at_line_6(
        0,
        0,
        (c"file.c".as_ptr().cast_mut()).cast_const(),
        12_u32,
        (c"once".as_ptr().cast_mut()).cast_const(),
        Box::new([]),
    );
    error_at_line_6(
        0,
        0,
        (c"file.c".as_ptr().cast_mut()).cast_const(),
        12_u32,
        (c"twice".as_ptr().cast_mut()).cast_const(),
        Box::new([]),
    );
    libc::printf(
        (c"%u\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_message_count_2),
    );
    libc::fflush(c_stdout());
    let mut dir: [libc::c_char; 14] = std::mem::transmute(*b"/tmp/dgXXXXXX\0");
    libc::mkdtemp(dir.as_mut_ptr());
    let mut path: [libc::c_char; 64] = [0 as libc::c_char; 64];
    libc::snprintf(
        path.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/a.txt".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        dir.as_mut_ptr(),
    );
    let mut f: *mut ::libc::FILE = libc::fopen(
        (path.as_mut_ptr()).cast_const(),
        (c"w".as_ptr().cast_mut()).cast_const(),
    );
    libc::fputs((c"hello".as_ptr().cast_mut()).cast_const(), f);
    libc::fseeko(f, (1_i64) as ::libc::off_t, ::libc::SEEK_SET);
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::ftell(f)) as i64,
    );
    let mut pos: ::libc::fpos64_t = std::mem::zeroed();
    libc::fgetpos64(f, &mut pos as *mut ::libc::fpos64_t);
    libc::fputs((c"E".as_ptr().cast_mut()).cast_const(), f);
    libc::fsetpos64(f, (&raw mut pos as *mut ::libc::fpos64_t).cast_const());
    libc::fputs((c"e".as_ptr().cast_mut()).cast_const(), f);
    libc::fclose(f);
    libc::snprintf(
        path.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/b.txt".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        dir.as_mut_ptr(),
    );
    let mut fd: i32 = libc::open(
        (path.as_mut_ptr()).cast_const() as *const i8,
        ((::libc::O_RDWR) | (::libc::O_CREAT)) as i32,
        384,
    );
    libc::pwrite(
        fd as i32,
        (c"xyz".as_ptr().cast_mut() as *const ::libc::c_void) as *const ::libc::c_void,
        3_usize as usize,
        2_i64 as i64,
    );
    libc::printf(
        (c"%ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (libc::lseek(fd, 0_i64, ::libc::SEEK_END)) as i64,
    );
    let mut st: ::libc::stat = std::mem::zeroed();
    libc::fstat(fd, &mut st as *mut ::libc::stat);
    libc::printf(
        (c"%ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        st.st_size as i64,
        libc::fcntl(fd as i32, 1 as i32),
    );
    let mut one: [libc::c_char; 3] = [0 as libc::c_char; 3];
    let mut two: [libc::c_char; 3] = [0 as libc::c_char; 3];
    let mut v: [::libc::iovec; 2] = [
        {
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = one.as_mut_ptr() as *mut ::libc::c_void;
            __record.iov_len = 2_usize;
            __record
        },
        {
            let mut __record: ::libc::iovec = std::mem::zeroed();
            __record.iov_base = two.as_mut_ptr() as *mut ::libc::c_void;
            __record.iov_len = 2_usize;
            __record
        },
    ];
    libc::printf(
        (c"%zd %d%d %.2s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        preadv2_foreign(fd, (v.as_mut_ptr()).cast_const(), 2, 1 as ::libc::off_t, 0),
        one[(0) as usize] as i32,
        ((one[(1) as usize] as i32) == ('x' as i32)) as i32,
        two.as_mut_ptr(),
    );
    let mut w: [::libc::iovec; 1] = [{
        let mut __record: ::libc::iovec = std::mem::zeroed();
        __record.iov_base = c"!!".as_ptr().cast_mut() as *mut ::libc::c_void;
        __record.iov_len = 2_usize;
        __record
    }];
    libc::printf(
        (c"%zd\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pwritev2_foreign(fd, (w.as_mut_ptr()).cast_const(), 1, 0 as ::libc::off_t, 0),
    );
    libc::close(fd);
    let mut d: *mut ::libc::DIR = libc::opendir((dir.as_mut_ptr()).cast_const());
    let mut n: i32 = 0;
    let mut e: *mut ::libc::dirent = std::ptr::null_mut();
    'loop_: while !({
        e = libc::readdir(d);
        e
    })
    .is_null()
    {
        n.prefix_inc();
    }
    libc::closedir(d);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
    let mut list: *mut *mut ::libc::dirent = std::ptr::null_mut();
    let mut root: i32 = libc::open(
        (c"/tmp".as_ptr().cast_mut()).cast_const() as *const i8,
        ((::libc::O_RDONLY) | (65536)) as i32,
    );
    n = __cpp2rust_scandirat_0(
        root,
        (dir.as_mut_ptr().offset((5) as isize)).cast_const(),
        &mut list as *mut *mut *mut ::libc::dirent,
        Some(dots_31 as unsafe fn(*const ::libc::dirent) -> i32),
        Some(
            alphasort_pointer_33
                as unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32,
        ),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                libc::printf(
                    (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (*(*list.offset((i) as isize))).d_name.as_mut_ptr(),
                );
                c_free((*list.offset((i) as isize)) as *mut ::libc::c_void);
            }
            i.prefix_inc();
        }
    }
    c_free(list as *mut ::libc::c_void);
    libc::close(root);
    libc::snprintf(
        path.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/*.txt".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        dir.as_mut_ptr(),
    );
    let mut g: ::libc::glob_t = std::mem::zeroed();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::glob(
            (path.as_mut_ptr()).cast_const(),
            0,
            std::mem::transmute::<
                Option<unsafe fn(*const libc::c_char, i32) -> i32>,
                Option<extern "C" fn(*const libc::c_char, i32) -> i32>,
            >(None),
            &mut g as *mut ::libc::glob_t,
        ),
    );
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        g.gl_pathc,
    );
    libc::globfree(&mut g as *mut ::libc::glob_t);
    libc::snprintf(
        path.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/a.txt".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        dir.as_mut_ptr(),
    );
    f = libc::fopen(
        (path.as_mut_ptr()).cast_const(),
        (c"r".as_ptr().cast_mut()).cast_const(),
    );
    let mut line: [libc::c_char; 10] = [0 as libc::c_char; 10];
    libc::puts((libc::fgets(line.as_mut_ptr(), 10, f)).cast_const());
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::fgetc(f),
        ((libc::feof(f)) != (0)) as i32,
        libc::ferror(f),
    );
    libc::clearerr(f);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::feof(f),
    );
    libc::fclose(f);
    libc::unlink((path.as_mut_ptr()).cast_const());
    libc::snprintf(
        path.as_mut_ptr() as *mut libc::c_char,
        64_usize as usize,
        (c"%s/b.txt".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        dir.as_mut_ptr(),
    );
    libc::unlink((path.as_mut_ptr()).cast_const());
    libc::rmdir((dir.as_mut_ptr()).cast_const());
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::syscall(39_i64 as i64)) == ((libc::getpid()) as i64)) as i32,
        ((libc::syscall(186_i64 as i64)) > (0_i64)) as i32,
    );
    let mut text: [libc::c_char; 16] = [0 as libc::c_char; 16];
    let mut p: [i32; 2] = [0_i32; 2];
    libc::pipe(p.as_mut_ptr());
    libc::printf(
        (c"%ld ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::syscall(
            1_i64 as i64,
            p[(1) as usize],
            c"data".as_ptr().cast_mut(),
            4,
        ),
    );
    libc::printf(
        (c"%ld %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::syscall(0_i64 as i64, p[(0) as usize], text.as_mut_ptr(), 15),
        text.as_mut_ptr(),
    );
    libc::printf(
        (c"%ld %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::syscall(3_i64 as i64, 999),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EBADF)) as i32,
    );
    let mut ev: epoll_event = epoll_event {
        events: (1_u32),
        data: epoll_data {
            fd: p[(0) as usize],
        },
    };
    let mut got: [epoll_event; 4] = [<epoll_event>::default(); 4];
    let mut ep: i32 = libc::epoll_create1(0 as i32);
    epoll_ctl_foreign(ep, 1, p[(0) as usize], &mut ev as *mut epoll_event);
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_17(&mut set as *mut __sigset_t_struct);
    sigaddset_18(&mut set as *mut __sigset_t_struct, 10);
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        epoll_pwait_24(
            ep,
            got.as_mut_ptr(),
            4,
            0,
            (&raw mut set as *mut __sigset_t_struct).cast_const(),
        ),
    );
    libc::write(
        p[(1) as usize],
        c"x".as_ptr().cast_mut() as *const ::libc::c_void,
        1_usize,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        epoll_pwait_24(
            ep,
            got.as_mut_ptr(),
            4,
            -1_i32,
            (&raw mut set as *mut __sigset_t_struct).cast_const(),
        ),
        ((got[(0) as usize].data.fd) == (p[(0) as usize])) as i32,
    );
    let mut ts: ::libc::timespec = {
        let mut __record: ::libc::timespec = std::mem::zeroed();
        __record.tv_nsec = 1000_i64;
        __record
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        epoll_pwait2_25(
            ep,
            got.as_mut_ptr(),
            4,
            (&raw mut ts as *mut ::libc::timespec).cast_const(),
            std::ptr::null(),
        ),
    );
    libc::close(ep);
    sysv_signal_23(10, Some(once_28 as unsafe fn(i32)));
    libcc2rs::raise_signal_unsafe(10);
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut count_26))))
            == (10)) as i32,
        ((libcc2rs::set_signal_handler_unsafe(
            10,
            (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(1 as usize)),
        ))
        .is_none()) as i32,
    );
    libcc2rs::set_signal_handler_unsafe(
        10,
        (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(0 as usize)),
    );
    let mut act: sigaction = sigaction {
        __sigaction_handler: anon_13 {
            sa_sigaction: Some(
                info_29 as unsafe fn(i32, *mut siginfo_t_struct, *mut ::libc::c_void),
            ),
        },
        sa_mask: <__sigset_t_struct>::default(),
        sa_flags: 4,
        sa_restorer: None,
    };
    sigaction_22(
        12,
        (&raw mut act as *mut sigaction).cast_const(),
        std::ptr::null_mut(),
    );
    let mut sv: sigval = sigval { sival_int: 42 };
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_sigqueue_21(libc::pthread_self(), 12, sv),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ::libcc2rs::volatile_load_unsafe(&mut (*libcc2rs::LazyStatic::get(&raw mut value_27))),
    );
    let mut attr: ::libc::pthread_attr_t = std::mem::zeroed();
    libc::pthread_attr_init(&mut attr as *mut ::libc::pthread_attr_t);
    let mut cpus: cpu_set_t = <cpu_set_t>::default();
    let mut back: cpu_set_t = <cpu_set_t>::default();
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_0 = { (&mut cpus as *mut cpu_set_t) as *mut ::libc::c_void };
            let byte_0 = (__tmp_0) as *mut u8;
            for offset in 0..(::std::mem::size_of::<cpu_set_t>()) {
                *byte_0.offset(offset as isize) = ('\0' as i32) as u8;
            }
            (__tmp_0)
        };
    }
    ({
        let ___cpusetsize: usize = ::std::mem::size_of::<cpu_set_t>();
        let ___cpuset: *mut cpu_set_t = &mut cpus as *mut cpu_set_t;
        sched_getaffinity_foreign(0, ___cpusetsize, ___cpuset)
    });
    let mut cpu: i32 = 0;
    'loop_: while !(({
        let mut __cpu: usize = (cpu) as usize;
        if ((__cpu).wrapping_div(8_usize)) < (::std::mem::size_of::<cpu_set_t>()) {
            (((*(((*(&mut cpus as *mut cpu_set_t)).__bits).as_mut_ptr() as *const u64).offset(
                (((__cpu) as u64).wrapping_div(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                )) as isize,
            )) & ((1 as u64)
                << (((__cpu) as u64).wrapping_rem(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                ))))
                != (0_u64)) as i32
        } else {
            0
        }
    }) != 0)
    {
        cpu.prefix_inc();
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_1 = { (&mut cpus as *mut cpu_set_t) as *mut ::libc::c_void };
            let byte_0 = (__tmp_1) as *mut u8;
            for offset in 0..(::std::mem::size_of::<cpu_set_t>()) {
                *byte_0.offset(offset as isize) = ('\0' as i32) as u8;
            }
            (__tmp_1)
        };
    }
    ({
        let mut __cpu: usize = (cpu) as usize;
        if ((__cpu).wrapping_div(8_usize)) < (::std::mem::size_of::<cpu_set_t>()) {
            (*(((*(&mut cpus as *mut cpu_set_t)).__bits).as_mut_ptr()).offset(
                (((__cpu) as u64).wrapping_div(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                )) as isize,
            )) |= (1 as u64)
                << (((__cpu) as u64).wrapping_rem(
                    ((8_usize).wrapping_mul(::std::mem::size_of::<u64>() as usize)) as u64,
                ));
        } else {
        }
    });
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        {
            let _size: usize = ::std::mem::size_of::<cpu_set_t>();
            let _cpus: *const cpu_set_t = (&raw mut cpus as *mut cpu_set_t).cast_const();
            pthread_attr_setaffinity_np_9(&mut attr as *mut ::libc::pthread_attr_t, _size, _cpus)
        },
    );
    {
        let _size: usize = ::std::mem::size_of::<cpu_set_t>();
        let _cpus: *mut cpu_set_t = &mut back as *mut cpu_set_t;
        pthread_attr_getaffinity_np_10(
            (&raw mut attr as *mut ::libc::pthread_attr_t).cast_const(),
            _size,
            _cpus,
        )
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (({
            let sa = core::slice::from_raw_parts(
                ((&mut cpus as *mut cpu_set_t) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<cpu_set_t>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&mut back as *mut cpu_set_t) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<cpu_set_t>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0)) as i32,
    );
    sigemptyset_17(&mut set as *mut __sigset_t_struct);
    sigaddset_18(&mut set as *mut __sigset_t_struct, 12);
    let mut mask: __sigset_t_struct = <__sigset_t_struct>::default();
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((pthread_attr_getsigmask_np_12(
            (&raw mut attr as *mut ::libc::pthread_attr_t).cast_const(),
            &mut mask as *mut __sigset_t_struct,
        )) == (-1_i32)) as i32,
    );
    pthread_attr_setsigmask_np_11(
        &mut attr as *mut ::libc::pthread_attr_t,
        (&raw mut set as *mut __sigset_t_struct).cast_const(),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_attr_getsigmask_np_12(
            (&raw mut attr as *mut ::libc::pthread_attr_t).cast_const(),
            &mut mask as *mut __sigset_t_struct,
        ),
        sigismember_19((&raw mut mask as *mut __sigset_t_struct).cast_const(), 12),
    );
    let mut t: u64 = 0_u64;
    let mut result: i32 = 0;
    libcc2rs::c_pthread_create_unsafe(
        &mut t as *mut u64,
        (&raw mut attr as *mut ::libc::pthread_attr_t).cast_const(),
        Some(masked_32 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void),
        (&mut result as *mut i32) as *mut ::libc::c_void,
    );
    libc::pthread_join(t, std::ptr::null_mut());
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        result,
    );
    libc::pthread_attr_destroy(&mut attr as *mut ::libc::pthread_attr_t);
    let mut frames: [*mut ::libc::c_void; 8] = [std::ptr::null_mut(); 8];
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((backtrace_foreign(frames.as_mut_ptr(), 8)) >= (0)) as i32,
    );
    let mut names: *mut *mut libc::c_char =
        backtrace_symbols_foreign((frames.as_mut_ptr()).cast_const(), 0);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (!((names).is_null())) as i32,
    );
    c_free(names as *mut ::libc::c_void);
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((dlopen_foreign((c"libno-such.so".as_ptr().cast_mut()).cast_const(), 2)).is_null()) as i32,
    );
    let mut message: *mut libc::c_char = dlerror_foreign();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::strncmp(
            (message).cast_const(),
            (c"libno-such.so: cannot open shared object file"
                .as_ptr()
                .cast_mut())
            .cast_const(),
            45_usize,
        ),
        ((dlerror_foreign()).is_null()) as i32,
    );
    0
}
pub unsafe fn alphasort_pointer_33(
    mut arg0: *mut *const ::libc::dirent,
    mut arg1: *mut *const ::libc::dirent,
) -> i32 {
    return libcc2rs::unsafe_dirent::alphasort(arg0, arg1);
}
::libcc2rs::foreign_function_unsafe!(sched_getaffinity_foreign = sched_getaffinity(a0: i32 , a1: usize , a2: *mut cpu_set_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(__sched_cpucount_foreign = __sched_cpucount(a0: usize , a1: *const cpu_set_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(preadv2_foreign = preadv2(a0: i32 , a1: *const ::libc::iovec , a2: i32 , a3: ::libc::off_t , a4: i32 , ) -> isize );
::libcc2rs::foreign_function_unsafe!(pwritev2_foreign = pwritev2(a0: i32 , a1: *const ::libc::iovec , a2: i32 , a3: ::libc::off_t , a4: i32 , ) -> isize );
::libcc2rs::foreign_function_unsafe!(epoll_ctl_foreign = epoll_ctl(a0: i32 , a1: i32 , a2: i32 , a3: *mut epoll_event , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(backtrace_foreign = backtrace(a0: *mut *mut ::libc::c_void , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(backtrace_symbols_foreign = backtrace_symbols(a0: *const *mut ::libc::c_void , a1: i32 , ) -> *mut *mut libc::c_char );
::libcc2rs::foreign_function_unsafe!(dlopen_foreign = dlopen(a0: *const libc::c_char , a1: i32 , ) -> *mut ::libc::c_void );
::libcc2rs::foreign_function_unsafe!(dlerror_foreign = dlerror() -> *mut libc::c_char );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_print_progname_1);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_message_count_2);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_error_one_per_line_3);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_actions_14);
    libcc2rs::LazyStatic::get(&raw mut count_26);
    libcc2rs::LazyStatic::get(&raw mut value_27);
}
