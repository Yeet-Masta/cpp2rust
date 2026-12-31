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
pub type anon_0 = u32;
pub const anon_0_thrd_success: anon_0 = 0;
pub const anon_0_thrd_busy: anon_0 = 1;
pub const anon_0_thrd_error: anon_0 = 2;
pub const anon_0_thrd_nomem: anon_0 = 3;
pub const anon_0_thrd_timedout: anon_0 = 4;
pub type anon_1 = u32;
pub const anon_1_mtx_plain: anon_1 = 0;
pub const anon_1_mtx_recursive: anon_1 = 1;
pub const anon_1_mtx_timed: anon_1 = 2;
pub unsafe fn cpp2rust_thrd_result_2(mut error: i32) -> i32 {
    return if ((error) == (0)) {
        (anon_0_thrd_success as i32)
    } else {
        if ((error) == (libc::EBUSY)) {
            (anon_0_thrd_busy as i32)
        } else {
            if ((error) == (libc::ENOMEM)) {
                (anon_0_thrd_nomem as i32)
            } else {
                if ((error) == (libc::ETIMEDOUT)) {
                    (anon_0_thrd_timedout as i32)
                } else {
                    (anon_0_thrd_error as i32)
                }
            }
        }
    };
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_thrd_start {
    pub start: Option<unsafe fn(*mut ::libc::c_void) -> i32>,
    pub arg: *mut ::libc::c_void,
}
pub unsafe fn cpp2rust_thrd_exit_value_3(mut result: i32) -> *mut ::libc::c_void {
    let mut value: *mut i32 = ((c_malloc((::std::mem::size_of::<i32>()))) as *mut i32);
    (*value) = result;
    return (value as *mut ::libc::c_void);
}
pub unsafe fn cpp2rust_thrd_run_4(mut arg: *mut ::libc::c_void) -> *mut ::libc::c_void {
    let mut data: *mut cpp2rust_thrd_start = (arg as *mut cpp2rust_thrd_start);
    let mut start: Option<unsafe fn(*mut ::libc::c_void) -> i32> = ((*data).start);
    let mut start_arg: *mut ::libc::c_void = (*data).arg;
    c_free((data as *mut ::libc::c_void));
    return cpp2rust_thrd_exit_value_3((start).unwrap()(start_arg));
}
pub unsafe fn thrd_create_5(
    mut thread: *mut u64,
    mut start: Option<unsafe fn(*mut ::libc::c_void) -> i32>,
    mut arg: *mut ::libc::c_void,
) -> i32 {
    let mut data: *mut cpp2rust_thrd_start =
        ((c_malloc((::std::mem::size_of::<cpp2rust_thrd_start>()))) as *mut cpp2rust_thrd_start);
    ((*data).start) = start;
    (*data).arg = arg;
    return cpp2rust_thrd_result_2(libcc2rs::c_pthread_create_unsafe(
        (thread),
        (std::ptr::null()),
        (Some(cpp2rust_thrd_run_4 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void)),
        (data as *mut ::libc::c_void),
    ));
}
pub unsafe fn thrd_equal_6(mut a: u64, mut b: u64) -> i32 {
    return libc::pthread_equal((a), (b));
}
pub unsafe fn thrd_current_7() -> u64 {
    return libc::pthread_self();
}
pub unsafe fn thrd_sleep_8(
    mut time: *const ::libc::timespec,
    mut left: *mut ::libc::timespec,
) -> i32 {
    return libc::nanosleep((time), (left));
}
pub unsafe fn thrd_yield_9() {
    libc::sched_yield();
}
pub unsafe fn thrd_join_10(mut thread: u64, mut result: *mut i32) -> i32 {
    let mut value: *mut ::libc::c_void = (0 as *mut ::libc::c_void);
    let mut error: i32 = libc::pthread_join((thread), (&mut value as *mut *mut ::libc::c_void));
    if (!((value).is_null())) {
        if (!((result).is_null())) {
            (*result) = (*(value as *mut i32));
        }
        c_free((value));
    }
    return cpp2rust_thrd_result_2(error);
}
pub unsafe fn mtx_init_11(mut mutex: *mut ::libc::pthread_mutex_t, mut type_: i32) -> i32 {
    let mut attr: ::libc::pthread_mutexattr_t = std::mem::zeroed();
    libc::pthread_mutexattr_init((&mut attr as *mut ::libc::pthread_mutexattr_t));
    if (((type_) & (anon_1_mtx_recursive as i32)) != 0) {
        libc::pthread_mutexattr_settype((&mut attr as *mut ::libc::pthread_mutexattr_t), (1_i32));
    }
    let mut error: i32 = libc::pthread_mutex_init(
        (mutex),
        ((&mut attr as *mut ::libc::pthread_mutexattr_t).cast_const()),
    );
    libc::pthread_mutexattr_destroy((&mut attr as *mut ::libc::pthread_mutexattr_t));
    return cpp2rust_thrd_result_2(error);
}
pub unsafe fn mtx_lock_12(mut mutex: *mut ::libc::pthread_mutex_t) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_mutex_lock((mutex)));
}
pub unsafe fn mtx_unlock_13(mut mutex: *mut ::libc::pthread_mutex_t) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_mutex_unlock((mutex)));
}
pub unsafe fn mtx_destroy_14(mut mutex: *mut ::libc::pthread_mutex_t) {
    libc::pthread_mutex_destroy((mutex));
}
pub unsafe fn call_once_15(mut flag: *mut i32, mut function: Option<unsafe fn()>) {
    libc::pthread_once((flag), std::mem::transmute((function)));
}
pub unsafe fn cnd_init_16(mut cond: *mut ::libc::pthread_cond_t) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_cond_init((cond), (std::ptr::null())));
}
pub unsafe fn cnd_broadcast_17(mut cond: *mut ::libc::pthread_cond_t) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_cond_broadcast((cond)));
}
pub unsafe fn cnd_wait_18(
    mut cond: *mut ::libc::pthread_cond_t,
    mut mutex: *mut ::libc::pthread_mutex_t,
) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_cond_wait((cond), (mutex)));
}
pub unsafe fn cnd_destroy_19(mut cond: *mut ::libc::pthread_cond_t) {
    libc::pthread_cond_destroy((cond));
}
pub unsafe fn tss_create_20(
    mut key: *mut u32,
    mut destructor: Option<unsafe fn(*mut ::libc::c_void)>,
) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_key_create(
        (key),
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*mut ::libc::c_void)>,
        >((destructor)),
    ));
}
pub unsafe fn tss_set_21(mut key: u32, mut value: *mut ::libc::c_void) -> i32 {
    return cpp2rust_thrd_result_2(libc::pthread_setspecific((key), ((value).cast_const())));
}
pub static mut m_22: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut c_23: libcc2rs::LazyStatic<::libc::pthread_cond_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut ready_24: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub static mut of_25: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0 });
pub static mut t_26: libcc2rs::LazyThreadLocal<i32> =
    libcc2rs::LazyThreadLocal::new(|| unsafe { 1 });
pub static mut key_27: libcc2rs::LazyStatic<u32> = libcc2rs::LazyStatic::new(|| unsafe { 0_u32 });
pub static mut d_28: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 0_i32 });
pub unsafe fn init_29() {
    (*libcc2rs::LazyStatic::get(&raw mut d_28)).postfix_inc();
}
pub unsafe fn del_30(mut p: *mut ::libc::c_void) {
    (*libcc2rs::LazyStatic::get(&raw mut d_28)) += (*(p as *mut i32));
}
pub unsafe fn work_31(mut a: *mut ::libc::c_void) -> i32 {
    call_once_15(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut of_25)) as *mut i32),
        Some(init_29 as unsafe fn()),
    );
    mtx_lock_12(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
    );
    'loop_: while !((*libcc2rs::LazyStatic::get(&raw mut ready_24)) != 0) {
        cnd_wait_18(
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_23)) as *mut ::libc::pthread_cond_t),
            (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
        );
    }
    mtx_unlock_13(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
    );
    tss_set_21(
        (*libcc2rs::LazyStatic::get(&raw mut key_27)),
        ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut v_32)) as *mut i32) as *mut ::libc::c_void),
    );
    (*libcc2rs::LazyThreadLocal::get(&raw mut t_26)).postfix_inc();
    return ((*(a as *mut i32)) + (*libcc2rs::LazyThreadLocal::get(&raw mut t_26)));
}
static mut v_32: libcc2rs::LazyStatic<i32> = libcc2rs::LazyStatic::new(|| unsafe { 4 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut __literal0: ::libc::timespec = std::mem::zeroed();
    let mut h: u64 = 0_u64;
    let mut a: i32 = 40;
    let mut r: i32 = 0_i32;
    mtx_init_11(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
        (anon_1_mtx_plain as i32),
    );
    cnd_init_16(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_23)) as *mut ::libc::pthread_cond_t),
    );
    tss_create_20(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut key_27)) as *mut u32),
        Some(del_30 as unsafe fn(*mut ::libc::c_void)),
    );
    call_once_15(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut of_25)) as *mut i32),
        Some(init_29 as unsafe fn()),
    );
    if ((thrd_create_5(
        (&mut h as *mut u64),
        Some(work_31 as unsafe fn(*mut ::libc::c_void) -> i32),
        ((&mut a as *mut i32) as *mut ::libc::c_void),
    )) != (anon_0_thrd_success as i32))
    {
        return 1;
    }
    mtx_lock_12(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
    );
    (*libcc2rs::LazyStatic::get(&raw mut ready_24)) = 1;
    cnd_broadcast_17(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_23)) as *mut ::libc::pthread_cond_t),
    );
    mtx_unlock_13(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
    );
    thrd_join_10(h, (&mut r as *mut i32));
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r),
        (*libcc2rs::LazyThreadLocal::get(&raw mut t_26)),
        (*libcc2rs::LazyStatic::get(&raw mut d_28)),
    );
    thrd_yield_9();
    thrd_sleep_8(
        (&mut (*{
            __literal0 = ({
                let mut __record: ::libc::timespec = std::mem::zeroed();
                __record.tv_nsec = 1000_i64;
                __record
            });
            (&mut __literal0 as *mut ::libc::timespec)
        }) as *mut ::libc::timespec)
            .cast_const(),
        std::ptr::null_mut(),
    );
    mtx_destroy_14(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut m_22)) as *mut ::libc::pthread_mutex_t),
    );
    cnd_destroy_19(
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut c_23)) as *mut ::libc::pthread_cond_t),
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((({
            let _a: u64 = thrd_current_7();
            let _b: u64 = thrd_current_7();
            thrd_equal_6(_a, _b)
        }) != (0)) as i32),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut m_22);
    libcc2rs::LazyStatic::get(&raw mut c_23);
    libcc2rs::LazyStatic::get(&raw mut ready_24);
    libcc2rs::LazyStatic::get(&raw mut of_25);
    libcc2rs::LazyStatic::get(&raw mut key_27);
    libcc2rs::LazyStatic::get(&raw mut d_28);
}
