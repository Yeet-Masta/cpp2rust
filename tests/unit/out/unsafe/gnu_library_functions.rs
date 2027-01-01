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
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct stack_t {
    pub ss_sp: *mut ::libc::c_void,
    pub ss_flags: i32,
    pub ss_size: usize,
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
    ((*libcc2rs::get_lazy(&raw mut __cpp2rust_actions_1))[(sig) as usize]).unwrap()(
        sig,
        &mut info as *mut siginfo_t_struct,
        std::ptr::null_mut(),
    );
}
pub unsafe fn sigemptyset_4(mut set: *mut __sigset_t_struct) -> i32 {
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
pub unsafe fn sigaddset_5(mut set: *mut __sigset_t_struct, mut sig: i32) -> i32 {
    if ((sig) < (1)) || ((sig) > (64)) || ((sig) == (32)) || ((sig) == (33)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*set).__val[(0) as usize] |= (1_u64) << ((sig) - (1));
    return 0;
}
pub unsafe fn sigismember_6(mut set: *const __sigset_t_struct, mut sig: i32) -> i32 {
    if ((sig) < (1)) || ((sig) > (64)) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    return ((((*set).__val[(0) as usize]) >> ((sig) - (1))) & (1_u64)) as i32;
}
pub unsafe fn sigisemptyset_7(mut set: *const __sigset_t_struct) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize))
        {
            'for_body: {
                if (*set).__val[(i) as usize] != 0 {
                    return 0;
                }
            }
            i.prefix_inc();
        }
    }
    return 1;
}
pub unsafe fn sigandset_8(
    mut set: *mut __sigset_t_struct,
    mut left: *const __sigset_t_struct,
    mut right: *const __sigset_t_struct,
) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize))
        {
            'for_body: {
                (*set).__val[(i) as usize] =
                    ((*left).__val[(i) as usize]) & ((*right).__val[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn sigorset_9(
    mut set: *mut __sigset_t_struct,
    mut left: *const __sigset_t_struct,
    mut right: *const __sigset_t_struct,
) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i as usize)
            < ((::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize))
        {
            'for_body: {
                (*set).__val[(i) as usize] =
                    ((*left).__val[(i) as usize]) | ((*right).__val[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn pthread_sigmask_10(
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
        sigemptyset_4(old);
        (*old).__val[(0) as usize] = mask;
    }
    return error;
}
pub unsafe fn sigprocmask_11(
    mut how: i32,
    mut set: *const __sigset_t_struct,
    mut old: *mut __sigset_t_struct,
) -> i32 {
    let mut error: i32 = pthread_sigmask_10(how, set, old);
    if error != 0 {
        (*libcc2rs::cpp2rust_errno_unsafe()) = error;
        return -1_i32;
    }
    return 0;
}
pub unsafe fn sigaction_12(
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
        previous = (*libcc2rs::get_lazy(&raw mut __cpp2rust_actions_1))[(sig) as usize];
    }
    if (!(act).is_null()) && ((((*act).sa_flags) & (4)) != 0) {
        if ((sig) > (0)) && ((sig) < (65)) {
            (*libcc2rs::get_lazy(&raw mut __cpp2rust_actions_1))[(sig) as usize] =
                (*act).__sigaction_handler.sa_sigaction;
        }
        libcc2rs::set_siginfo_handler_unsafe(Some(
            __cpp2rust_handle_info_3 as unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64),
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
        sigemptyset_4(&mut (*old).sa_mask as *mut __sigset_t_struct);
        (*old).sa_mask.__val[(0) as usize] = mask;
        if ((flags) & (4)) != 0 {
            ((*old).__sigaction_handler.sa_sigaction) = previous;
            return 0;
        }
        ((*old).__sigaction_handler.sa_handler) = handler;
    }
    return 0;
}
pub unsafe fn sigaltstack_13(mut stack: *const stack_t, mut old: *mut stack_t) -> i32 {
    let mut old_stack: *mut ::libc::c_void = std::ptr::null_mut();
    let mut old_flags: i32 = 0_i32;
    let mut old_size: u64 = 0_u64;
    let mut result: i32 = {
        let __new = ::libc::stack_t {
            ss_sp: (if !(stack).is_null() {
                (*stack).ss_sp
            } else {
                std::ptr::null_mut()
            }),
            ss_flags: (if !(stack).is_null() {
                (*stack).ss_flags
            } else {
                0
            }),
            ss_size: (if !(stack).is_null() {
                (*stack).ss_size
            } else {
                0_usize
            } as u64) as usize,
        };
        let mut __old = ::std::mem::zeroed::<::libc::stack_t>();
        let __new = if ((!((stack).is_null())) as i32) != 0 {
            &raw const __new
        } else {
            ::std::ptr::null()
        };
        let __result = ::libc::sigaltstack(__new, &mut __old);
        *(&mut old_stack as *mut *mut ::libc::c_void) = __old.ss_sp;
        *(&mut old_flags as *mut i32) = __old.ss_flags;
        *(&mut old_size as *mut u64) = __old.ss_size as u64;
        __result
    };
    if ((result) == (0)) && (!(old).is_null()) {
        (*old).ss_sp = old_stack;
        (*old).ss_flags = old_flags;
        (*old).ss_size = old_size as usize;
    }
    return result;
}
pub unsafe fn sigset_14(
    mut sig: i32,
    mut handler: Option<unsafe fn(i32)>,
) -> Option<unsafe fn(i32)> {
    let mut set: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut old_set: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_4(&mut set as *mut __sigset_t_struct);
    if (sigaddset_5(&mut set as *mut __sigset_t_struct, sig)) < (0) {
        return (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize));
    }
    let mut action: sigaction = <sigaction>::default();
    if (handler) == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(2 as usize)) {
        if ((sigprocmask_11(
            0,
            (&raw mut set as *mut __sigset_t_struct).cast_const(),
            &mut old_set as *mut __sigset_t_struct,
        )) < (0))
            || ((sigaction_12(sig, std::ptr::null(), &mut action as *mut sigaction)) < (0))
        {
            return (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize));
        }
    } else {
        let mut new_action: sigaction = <sigaction>::default();
        (new_action.__sigaction_handler.sa_handler) = handler;
        new_action.sa_flags = 0;
        sigemptyset_4(&mut new_action.sa_mask as *mut __sigset_t_struct);
        if ((sigaction_12(
            sig,
            (&raw mut new_action as *mut sigaction).cast_const(),
            &mut action as *mut sigaction,
        )) < (0))
            || ((sigprocmask_11(
                1,
                (&raw mut set as *mut __sigset_t_struct).cast_const(),
                &mut old_set as *mut __sigset_t_struct,
            )) < (0))
        {
            return (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize));
        }
    }
    return if sigismember_6(
        (&raw mut old_set as *mut __sigset_t_struct).cast_const(),
        sig,
    ) != 0
    {
        std::mem::transmute::<usize, Option<unsafe fn(i32)>>(2 as usize)
    } else {
        action.__sigaction_handler.sa_handler
    };
}
pub unsafe fn psiginfo_15(mut info: *const siginfo_t_struct, mut text: *const libc::c_char) {
    let mut sig: i32 = (*info).si_signo;
    let mut value: i64 = (*info).si_pid as i64;
    if (sig) == (29) {
        value = (*info).si_band;
    } else if ((sig) == (4)) || ((sig) == (8)) || ((sig) == (11)) || ((sig) == (7)) {
        value = ((*info).si_addr as i64).clone();
    }
    {
        let __text: &[u8] = if (text).is_null() {
            b""
        } else {
            ::std::ffi::CStr::from_ptr(text).to_bytes()
        };
        libcc2rs::print_signal(
            __text,
            (sig, (*info).si_code),
            value,
            (*info).si_uid as u32,
            if (sig) == (17) { (*info).si_status } else { 0 },
        )
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct random_data {
    pub fptr: *mut i32,
    pub rptr: *mut i32,
    pub state: *mut i32,
    pub rand_type: i32,
    pub rand_deg: i32,
    pub rand_sep: i32,
    pub end_ptr: *mut i32,
}
pub unsafe fn random_r_16(mut data: *mut random_data, mut result: *mut i32) -> i32 {
    let mut state: *mut i32 = (*data).state;
    if ((*data).rand_type) == (0) {
        (*state.offset((0) as isize)) = (((((*state.offset((0) as isize)) as u32)
            .wrapping_mul(1103515245_u32 as u32))
        .wrapping_add(12345_u32 as u32))
            & (2147483647_u32)) as i32;
        (*result) = *state.offset((0) as isize);
        return 0;
    }
    let mut front: *mut i32 = (*data).fptr;
    let mut rear: *mut i32 = (*data).rptr;
    let mut value: u32 = ((*front) as u32).wrapping_add((*rear) as u32);
    (*front) = value as i32;
    (*result) = ((value) >> (1)) as i32;
    front.prefix_inc();
    rear.prefix_inc();
    (*data).fptr = if (front) >= ((*data).end_ptr) {
        state
    } else {
        front
    };
    (*data).rptr = if (rear) >= ((*data).end_ptr) {
        state
    } else {
        rear
    };
    return 0;
}
pub unsafe fn srandom_r_17(mut seed: u32, mut data: *mut random_data) -> i32 {
    if (((*data).rand_type) < (0)) || (((*data).rand_type) > (4)) {
        return -1_i32;
    }
    let mut state: *mut i32 = (*data).state;
    (*state.offset((0) as isize)) = if (seed) == (0_u32) { 1 } else { seed as i32 };
    if ((*data).rand_type) == (0) {
        return 0;
    }
    let mut word: i64 = (*state.offset((0) as isize)) as i64;
    let mut degree: i32 = (*data).rand_deg;
    {
        let mut i: i32 = 1;
        'loop_: while (i) < (degree) {
            'for_body: {
                word = ((16807_i64) * ((word) % (127773_i64)))
                    - ((2836_i64) * ((word) / (127773_i64)));
                if (word) < (0_i64) {
                    word += 2147483647_i64;
                }
                (*state.offset((i) as isize)) = word as i32;
            }
            i.prefix_inc();
        }
    }
    (*data).fptr = &mut (*state.offset(((*data).rand_sep) as isize)) as *mut i32;
    (*data).rptr = &mut (*state.offset((0) as isize)) as *mut i32;
    {
        let mut skipped: i32 = 0;
        'loop_: while (skipped) < ((degree) * (10)) {
            'for_body: {
                let mut ignored: i32 = 0_i32;
                random_r_16(data, &mut ignored as *mut i32);
            }
            skipped.prefix_inc();
        }
    }
    return 0;
}
pub unsafe fn initstate_r_18(
    mut seed: u32,
    mut memory: *mut libc::c_char,
    mut size: usize,
    mut data: *mut random_data,
) -> i32 {
    if (size) < (8_usize) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    let mut old: *mut i32 = (*data).state;
    if !((old).is_null()) {
        (*old.offset((-1_i32) as isize)) = if ((*data).rand_type) == (0) {
            0
        } else {
            (((5_i64)
                * ((((*data).rptr as usize)
                    .wrapping_sub(old as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<i32>().cast_signed()) as i64))
                + ((*data).rand_type as i64)) as i32
        };
    }
    let mut type_: i32 = if (size) >= (256_usize) {
        4
    } else {
        if (size) >= (128_usize) {
            3
        } else {
            if (size) >= (64_usize) {
                2
            } else {
                if (size) >= (32_usize) { 1 } else { 0 }
            }
        }
    };
    let mut state: *mut i32 = (memory as *mut i32).offset((1) as isize);
    (*data).rand_type = type_;
    (*data).rand_deg =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut degrees_19))[(type_) as usize];
    (*data).rand_sep =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut separations_20))[(type_) as usize];
    (*data).end_ptr = &mut (*state.offset(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut degrees_19))[(type_) as usize]) as isize,
    )) as *mut i32;
    (*data).state = state;
    srandom_r_17(seed, data);
    (*state.offset((-1_i32) as isize)) = if (type_) == (0) {
        0
    } else {
        (((5_i64)
            * ((((*data).rptr as usize)
                .wrapping_sub(state as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64))
            + (type_ as i64)) as i32
    };
    return 0;
}
static mut degrees_19: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0, 7, 15, 31, 63] });
static mut separations_20: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0, 3, 1, 3, 1] });
pub unsafe fn setstate_r_21(mut memory: *mut libc::c_char, mut data: *mut random_data) -> i32 {
    let mut old: *mut i32 = (*data).state;
    (*old.offset((-1_i32) as isize)) = if ((*data).rand_type) == (0) {
        0
    } else {
        (((5_i64)
            * ((((*data).rptr as usize)
                .wrapping_sub(old as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64))
            + ((*data).rand_type as i64)) as i32
    };
    let mut state: *mut i32 = (memory as *mut i32).offset((1) as isize);
    let mut type_: i32 = (*state.offset((-1_i32) as isize)) % (5);
    if (type_) < (0) {
        (*libcc2rs::cpp2rust_errno_unsafe()) = libc::EINVAL;
        return -1_i32;
    }
    (*data).rand_type = type_;
    (*data).rand_deg =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut degrees_22))[(type_) as usize];
    (*data).rand_sep =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut separations_23))[(type_) as usize];
    if (type_) != (0) {
        let mut rear: i32 = (*state.offset((-1_i32) as isize)) / (5);
        (*data).rptr = &mut (*state.offset((rear) as isize)) as *mut i32;
        (*data).fptr = &mut (*state.offset(
            (((rear)
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut separations_23))
                    [(type_) as usize]))
                % ((*std::cell::LazyCell::force_mut(&mut *&raw mut degrees_22))[(type_) as usize]))
                as isize,
        )) as *mut i32;
    }
    (*data).state = state;
    (*data).end_ptr = &mut (*state.offset(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut degrees_22))[(type_) as usize]) as isize,
    )) as *mut i32;
    return 0;
}
static mut degrees_22: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0, 7, 15, 31, 63] });
static mut separations_23: std::cell::LazyCell<[i32; 5]> =
    std::cell::LazyCell::new(|| unsafe { [0, 3, 1, 3, 1] });
pub static mut __cpp2rust_getdate_err_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn getdate_25(mut string: *const libc::c_char) -> *mut ::libc::tm {
    let mut error: i32 = libcc2rs::c_api::getdate_r(
        string,
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_26)) as *mut ::libc::tm,
    );
    if error != 0 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_getdate_err_24)) = error;
        return std::ptr::null_mut();
    }
    return &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut result_26)) as *mut ::libc::tm;
}
static mut result_26: std::cell::LazyCell<::libc::tm> =
    std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub unsafe fn fgetws_27(mut to: *mut i32, mut size: i32, mut file: *mut ::libc::FILE) -> *mut i32 {
    let mut count: i32 = 0;
    'loop_: while (count) < ((size) - (1)) {
        let mut c: u32 = libcc2rs::c_api::fgetwc(file);
        if (c) == (4294967295_u32) {
            if ((count) == (0)) || (libc::ferror(file) != 0) {
                return std::ptr::null_mut();
            }
            break;
        }
        (*to.offset((count) as isize)) = c as i32;
        count.prefix_inc();
        if (c) == ((10 as i32) as u32) {
            break;
        }
    }
    if (size) <= (0) {
        return std::ptr::null_mut();
    }
    (*to.offset((count) as isize)) = 0 as i32;
    return to;
}
pub unsafe fn wmempcpy_28(mut to: *mut i32, mut from: *const i32, mut size: usize) -> *mut i32 {
    return {
        std::ptr::copy_nonoverlapping(from, to, size);
        to
    }
    .offset((size) as isize);
}
pub unsafe fn getwc_unlocked_29(mut stream: *mut ::libc::FILE) -> u32 {
    return libcc2rs::c_api::fgetwc(stream);
}
pub unsafe fn fgetwc_unlocked_30(mut stream: *mut ::libc::FILE) -> u32 {
    return libcc2rs::c_api::fgetwc(stream);
}
pub unsafe fn fgetws_unlocked_31(
    mut to: *mut i32,
    mut size: i32,
    mut stream: *mut ::libc::FILE,
) -> *mut i32 {
    return fgetws_27(to, size, stream);
}
pub unsafe fn putwc_unlocked_32(mut c: i32, mut stream: *mut ::libc::FILE) -> u32 {
    return libcc2rs::c_api::fputwc(c, stream);
}
pub unsafe fn fputwc_unlocked_33(mut c: i32, mut stream: *mut ::libc::FILE) -> u32 {
    return libcc2rs::c_api::fputwc(c, stream);
}
pub unsafe fn fputws_unlocked_34(mut from: *const i32, mut stream: *mut ::libc::FILE) -> i32 {
    return libcc2rs::c_api::fputws(from, stream);
}
pub unsafe fn wctrans_35(mut name: *const libc::c_char) -> *const i32 {
    if (libc::strcmp(name, (c"tolower".as_ptr().cast_mut()).cast_const())) == (0) {
        return 1 as *const i32;
    }
    return (if (libc::strcmp(name, (c"toupper".as_ptr().cast_mut()).cast_const())) == (0) {
        2_i64
    } else {
        0_i64
    }) as *const i32;
}
pub unsafe fn towctrans_36(mut c: u32, mut mapping: *const i32) -> u32 {
    'switch: {
        match { mapping as i64 } {
            __v if __v == 1_i64 => {
                return libcc2rs::ctype::towlower(c);
            }
            __v if __v == 2_i64 => {
                return libcc2rs::ctype::towupper(c);
            }
            _ => {
                return c;
            }
        }
    };
    0_u32
}
pub unsafe fn numbers_37() {
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (5) {
            'for_body: {
                let mut data: random_data = random_data {
                    fptr: std::ptr::null_mut(),
                    rptr: std::ptr::null_mut(),
                    state: std::ptr::null_mut(),
                    rand_type: 0_i32,
                    rand_deg: 0_i32,
                    rand_sep: 0_i32,
                    end_ptr: std::ptr::null_mut(),
                };
                let mut state: libcc2rs::Aligned<[libc::c_char; 256], libcc2rs::Align8> =
                    libcc2rs::Aligned::new([0 as libc::c_char; 256]);
                let mut other: libcc2rs::Aligned<[libc::c_char; 64], libcc2rs::Align8> =
                    libcc2rs::Aligned::new([0 as libc::c_char; 64]);
                let mut n: i32 = 0_i32;
                libc::printf(
                    (c"%d:".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    {
                        let _seed: u32 = ((42) + (i)) as u32;
                        let _size: usize =
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut sizes_38))
                                [(i) as usize];
                        initstate_r_18(
                            _seed,
                            state.value.as_mut_ptr(),
                            _size,
                            &mut data as *mut random_data,
                        )
                    },
                );
                {
                    let mut j: i32 = 0;
                    'loop_: while (j) < (70) {
                        'for_body: {
                            random_r_16(&mut data as *mut random_data, &mut n as *mut i32);
                        }
                        j.prefix_inc();
                    }
                }
                libc::printf(
                    (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    n,
                );
                {
                    let _memory: *mut libc::c_char = other.value.as_mut_ptr();
                    let _size: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    initstate_r_18(7_u32, _memory, _size, &mut data as *mut random_data)
                };
                random_r_16(&mut data as *mut random_data, &mut n as *mut i32);
                libc::printf(
                    (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    n,
                );
                setstate_r_21(state.value.as_mut_ptr(), &mut data as *mut random_data);
                random_r_16(&mut data as *mut random_data, &mut n as *mut i32);
                libc::printf(
                    (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    n,
                );
                srandom_r_17(0_u32, &mut data as *mut random_data);
                random_r_16(&mut data as *mut random_data, &mut n as *mut i32);
                libc::printf(
                    (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    n,
                );
            }
            i.prefix_inc();
        }
    }
    let mut seed: [u16; 3] = [1_u16, 2_u16, 3_u16];
    libcc2rs::c_api::seed48(seed.as_mut_ptr());
    libc::printf(
        (c"%ld".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libcc2rs::c_lrand48(),
    );
    let mut old: *mut u16 = libcc2rs::c_api::seed48(seed.as_mut_ptr());
    libc::printf(
        (c" %d %d %d %ld\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*old.offset((0) as isize)) as i32,
        (*old.offset((1) as isize)) as i32,
        (*old.offset((2) as isize)) as i32,
        libcc2rs::c_lrand48(),
    );
    let mut end: *mut libc::c_char = std::ptr::null_mut();
    libc::printf(
        (c"%lld %s %llu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::strtoll(
            (c"-77x".as_ptr().cast_mut()).cast_const(),
            &mut end as *mut *mut libc::c_char,
            10,
        ),
        end,
        libc::strtoull(
            (c"0xff".as_ptr().cast_mut()).cast_const(),
            std::ptr::null_mut(),
            0,
        ),
    );
}
static mut sizes_38: std::cell::LazyCell<[usize; 5]> =
    std::cell::LazyCell::new(|| unsafe { [8_usize, 32_usize, 64_usize, 128_usize, 256_usize] });
pub unsafe fn on_39(mut s: i32) {
    libc::printf(
        (c"signal %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        s,
    );
}
pub unsafe fn signals_40() {
    let mut a: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut b: __sigset_t_struct = <__sigset_t_struct>::default();
    let mut c: __sigset_t_struct = <__sigset_t_struct>::default();
    sigemptyset_4(&mut a as *mut __sigset_t_struct);
    sigemptyset_4(&mut b as *mut __sigset_t_struct);
    sigaddset_5(&mut a as *mut __sigset_t_struct, 1);
    sigaddset_5(&mut a as *mut __sigset_t_struct, 2);
    sigaddset_5(&mut b as *mut __sigset_t_struct, 2);
    sigaddset_5(&mut b as *mut __sigset_t_struct, 3);
    libc::printf(
        (c"%d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigisemptyset_7((&raw mut a as *mut __sigset_t_struct).cast_const()),
        sigandset_8(
            &mut c as *mut __sigset_t_struct,
            (&raw mut a as *mut __sigset_t_struct).cast_const(),
            (&raw mut b as *mut __sigset_t_struct).cast_const(),
        ),
    );
    {
        let mut i: i32 = 1;
        'loop_: while (i) < (5) {
            'for_body: {
                libc::printf(
                    (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    sigismember_6((&raw mut c as *mut __sigset_t_struct).cast_const(), i),
                );
            }
            i.prefix_inc();
        }
    }
    sigorset_9(
        &mut c as *mut __sigset_t_struct,
        (&raw mut a as *mut __sigset_t_struct).cast_const(),
        (&raw mut b as *mut __sigset_t_struct).cast_const(),
    );
    {
        let mut i: i32 = 1;
        'loop_: while (i) < (5) {
            'for_body: {
                libc::printf(
                    (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    sigismember_6((&raw mut c as *mut __sigset_t_struct).cast_const(), i),
                );
            }
            i.prefix_inc();
        }
    }
    sigemptyset_4(&mut c as *mut __sigset_t_struct);
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigisemptyset_7((&raw mut c as *mut __sigset_t_struct).cast_const()),
    );
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sigset_14(10, Some(on_39 as unsafe fn(i32)))).is_none()) as i32,
    );
    libcc2rs::raise_signal_unsafe(10);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sigset_14(
            10,
            (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(2 as usize)),
        )) == (Some(on_39 as unsafe fn(i32)))) as i32,
    );
    libcc2rs::raise_signal_unsafe(10);
    libc::puts((c"held".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sigset_14(10, Some(on_39 as unsafe fn(i32))))
            == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(2 as usize))) as i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((sigset_14(99, Some(on_39 as unsafe fn(i32))))
            == (std::mem::transmute::<usize, Option<unsafe fn(i32)>>(-1_i32 as usize)))
            as i32,
    );
    let mut s: stack_t = <stack_t>::default();
    let mut o: stack_t = <stack_t>::default();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigaltstack_13(std::ptr::null(), &mut o as *mut stack_t),
        0,
    );
    s.ss_sp = c_malloc(65536_usize);
    s.ss_size = 65536_usize;
    s.ss_flags = 0;
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigaltstack_13(
            (&raw mut s as *mut stack_t).cast_const(),
            std::ptr::null_mut(),
        ),
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigaltstack_13(std::ptr::null(), &mut o as *mut stack_t),
    );
    libc::printf(
        (c" %d %zu %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((o.ss_sp) == (s.ss_sp)) as i32,
        o.ss_size,
        o.ss_flags,
    );
    s.ss_size = 10_usize;
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigaltstack_13(
            (&raw mut s as *mut stack_t).cast_const(),
            std::ptr::null_mut(),
        ),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ENOMEM)) as i32,
    );
    s.ss_flags = 2_i32;
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sigaltstack_13(
            (&raw mut s as *mut stack_t).cast_const(),
            &mut o as *mut stack_t,
        ),
    );
    libc::fflush(c_stdout());
    libc::dup2(1, 2);
    let mut info: siginfo_t_struct = siginfo_t_struct {
        si_signo: 0,
        si_errno: 0_i32,
        si_code: 0_i32,
        si_pid: 0_i32,
        si_uid: 0 as ::libc::uid_t,
        si_status: 0_i32,
        si_addr: std::ptr::null_mut(),
        si_value: <sigval>::default(),
        si_band: 0_i64,
        si_fd: 0_i32,
        si_timerid: 0_i32,
        si_overrun: 0_i32,
        __pad: [0; 17],
    };
    info.si_signo = 11;
    info.si_code = 1_i32;
    info.si_addr = 4660 as *mut ::libc::c_void;
    psiginfo_15(
        (&raw mut info as *mut siginfo_t_struct).cast_const(),
        (c"a".as_ptr().cast_mut()).cast_const(),
    );
    info.si_signo = 17;
    info.si_code = 1_i32;
    info.si_pid = 5;
    info.si_uid = 6 as ::libc::uid_t;
    info.si_status = 7;
    psiginfo_15(
        (&raw mut info as *mut siginfo_t_struct).cast_const(),
        std::ptr::null(),
    );
    info.si_signo = 36;
    info.si_code = -1_i32;
    psiginfo_15(
        (&raw mut info as *mut siginfo_t_struct).cast_const(),
        (c"".as_ptr().cast_mut()).cast_const(),
    );
    info.si_signo = 60;
    info.si_code = 77;
    psiginfo_15(
        (&raw mut info as *mut siginfo_t_struct).cast_const(),
        (c"b".as_ptr().cast_mut()).cast_const(),
    );
    info.si_signo = 80;
    psiginfo_15(
        (&raw mut info as *mut siginfo_t_struct).cast_const(),
        (c"c".as_ptr().cast_mut()).cast_const(),
    );
    info.si_signo = 8;
    info.si_code = 6;
    info.si_addr = std::ptr::null_mut();
    psiginfo_15(
        (&raw mut info as *mut siginfo_t_struct).cast_const(),
        (c"d".as_ptr().cast_mut()).cast_const(),
    );
}
pub unsafe fn wide_41() {
    libc::printf(
        (c"%lc%lc%lc %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        towctrans_36(
            (97 as i32) as u32,
            wctrans_35((c"toupper".as_ptr().cast_mut()).cast_const()),
        ),
        towctrans_36(
            (66 as i32) as u32,
            wctrans_35((c"tolower".as_ptr().cast_mut()).cast_const()),
        ),
        towctrans_36((99 as i32) as u32, std::ptr::null()),
        ((wctrans_35((c"x".as_ptr().cast_mut()).cast_const())).is_null()) as i32,
    );
    let mut w: [i32; 9] = [0_i32; 9];
    (*wmempcpy_28(
        w.as_mut_ptr(),
        ([97 as i32, 98 as i32, 99 as i32, 100 as i32, 0 as i32]
            .as_ptr()
            .cast_mut())
        .cast_const(),
        3_usize,
    )) = 0;
    libc::printf(
        (c"%ls\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        w.as_mut_ptr(),
    );
    let mut text: *mut i32 = std::ptr::null_mut();
    let mut size: usize = 0_usize;
    let mut f: *mut ::libc::FILE =
        libcc2rs::c_api::open_wmemstream(&mut text as *mut *mut i32, &mut size as *mut usize);
    libcc2rs::c_api::fputws(
        ([
            104 as i32, 101 as i32, 108 as i32, 108 as i32, 111 as i32, 0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const(),
        f,
    );
    libc::fflush(f);
    libc::printf(
        (c"%ls %zu".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        text,
        size,
    );
    libcc2rs::c_api::fwprintf(
        f as *mut ::libc::FILE,
        ([
            32 as i32, 37 as i32, 100 as i32, 32 as i32, 37 as i32, 108 as i32, 115 as i32,
            0 as i32,
        ]
        .as_ptr()
        .cast_mut())
        .cast_const() as *const i32,
        42,
        [120 as i32, 121 as i32, 122 as i32, 0 as i32]
            .as_ptr()
            .cast_mut(),
    );
    putwc_unlocked_32(33 as i32, f);
    libc::fclose(f);
    libc::printf(
        (c" [%ls] %zu %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        text,
        size,
        libc::wcslen((text).cast_const()),
    );
    c_free(text as *mut ::libc::c_void);
    f = libc::tmpfile();
    fputwc_unlocked_33(113 as i32, f);
    fputws_unlocked_34(
        ([114 as i32, 115 as i32, 10 as i32, 116 as i32, 0 as i32]
            .as_ptr()
            .cast_mut())
        .cast_const(),
        f,
    );
    libc::rewind(f);
    libc::printf(
        (c"%lc".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        getwc_unlocked_29(f),
    );
    fgetws_unlocked_31(w.as_mut_ptr(), 9, f);
    libc::printf(
        (c"%ls%lc".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        w.as_mut_ptr(),
        fgetwc_unlocked_30(f),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((getwc_unlocked_29(f)) == (4294967295_u32)) as i32,
    );
    libc::fclose(f);
}
pub unsafe fn dates_42() {
    let mut name: [libc::c_char; 16] = std::mem::transmute(*b"/tmp/maskXXXXXX\0");
    let mut fd: i32 = libc::mkstemp(name.as_mut_ptr());
    libcc2rs::c_api::dprintf(
        fd as i32,
        (c"%%Y-%%m-%%d %%H:%%M\n%%d.%%m.%%Y\n".as_ptr().cast_mut()).cast_const()
            as *const libc::c_char,
    );
    libc::close(fd);
    libc::unsetenv((c"DATEMSK".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((getdate_25((c"x".as_ptr().cast_mut()).cast_const())).is_null()) as i32,
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_getdate_err_24),
    );
    libc::setenv(
        (c"DATEMSK".as_ptr().cast_mut()).cast_const(),
        (name.as_mut_ptr()).cast_const(),
        1,
    );
    libc::setenv(
        (c"TZ".as_ptr().cast_mut()).cast_const(),
        (c"UTC".as_ptr().cast_mut()).cast_const(),
        1,
    );
    let mut t: *mut ::libc::tm = getdate_25((c"2031-02-03 04:05".as_ptr().cast_mut()).cast_const());
    libc::printf(
        (c"%d-%d-%d %d:%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (*t).tm_year,
        (*t).tm_mon,
        (*t).tm_mday,
        (*t).tm_hour,
        (*t).tm_min,
        (*t).tm_wday,
    );
    let mut r: ::libc::tm = std::mem::zeroed();
    libc::printf(
        (c"%d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libcc2rs::c_api::getdate_r(
            (c"3.4.2030".as_ptr().cast_mut()).cast_const(),
            &mut r as *mut ::libc::tm,
        ),
        r.tm_year,
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libcc2rs::c_api::getdate_r(
            (c"nonsense".as_ptr().cast_mut()).cast_const(),
            &mut r as *mut ::libc::tm,
        ),
    );
    libc::unlink((name.as_mut_ptr()).cast_const());
}
pub unsafe fn files_43() {
    let mut dir: [libc::c_char; 16] = std::mem::transmute(*b"/tmp/versXXXXXX\0");
    libc::mkdtemp(dir.as_mut_ptr());
    libc::chdir((dir.as_mut_ptr()).cast_const());
    let mut names: [*const libc::c_char; 6] = [
        (c"f10".as_ptr().cast_mut()).cast_const(),
        (c"f9".as_ptr().cast_mut()).cast_const(),
        (c"f1".as_ptr().cast_mut()).cast_const(),
        (c"f09".as_ptr().cast_mut()).cast_const(),
        (c"a2.10".as_ptr().cast_mut()).cast_const(),
        (c"a2.9".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc::fclose(libc::fopen(
                    names[(i) as usize],
                    (c"w".as_ptr().cast_mut()).cast_const(),
                ));
            }
            i.prefix_inc();
        }
    }
    let mut list: *mut *mut ::libc::dirent = std::ptr::null_mut();
    let mut n: i32 = libcc2rs::unsafe_dirent::scandir(
        (c".".as_ptr().cast_mut()).cast_const(),
        &mut list as *mut *mut *mut ::libc::dirent,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*const ::libc::dirent) -> i32>,
        >(None),
        std::mem::transmute::<
            Option<unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
            Option<extern "C" fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32>,
        >(Some(
            versionsort_pointer_44
                as unsafe fn(*mut *const ::libc::dirent, *mut *const ::libc::dirent) -> i32,
        )),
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
    libc::puts((c"".as_ptr().cast_mut()).cast_const());
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (6) {
            'for_body: {
                libc::unlink(names[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    libc::rmdir((dir.as_mut_ptr()).cast_const());
    let mut p: ::libc::passwd = {
        let mut __record: ::libc::passwd = std::mem::zeroed();
        __record.pw_name = c"joe".as_ptr().cast_mut();
        __record.pw_passwd = c"x".as_ptr().cast_mut();
        __record.pw_uid = 10 as ::libc::uid_t;
        __record.pw_gid = 20_u32;
        __record.pw_gecos = c"Joe: X".as_ptr().cast_mut();
        __record.pw_dir = c"/home/joe".as_ptr().cast_mut();
        __record.pw_shell = c"/bin/sh".as_ptr().cast_mut();
        __record
    };
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::putpwent(
            (&raw mut p as *mut ::libc::passwd).cast_const() as *const ::libc::passwd,
            c_stdout() as *mut ::libc::FILE,
        ),
    );
    p.pw_name = c"a:b".as_ptr().cast_mut();
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::putpwent(
            (&raw mut p as *mut ::libc::passwd).cast_const() as *const ::libc::passwd,
            c_stdout() as *mut ::libc::FILE,
        ),
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::EINVAL)) as i32,
    );
    p.pw_name = c"+nis".as_ptr().cast_mut();
    p.pw_passwd = std::ptr::null_mut();
    p.pw_gecos = std::ptr::null_mut();
    libc::putpwent(
        (&raw mut p as *mut ::libc::passwd).cast_const() as *const ::libc::passwd,
        c_stdout() as *mut ::libc::FILE,
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    numbers_37();
    wide_41();
    dates_42();
    files_43();
    signals_40();
    return 0;
}
pub unsafe fn versionsort_pointer_44(
    mut arg0: *mut *const ::libc::dirent,
    mut arg1: *mut *const ::libc::dirent,
) -> i32 {
    return libcc2rs::unsafe_dirent::versionsort(arg0, arg1);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const __cpp2rust_actions_1);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_getdate_err_24);
}
