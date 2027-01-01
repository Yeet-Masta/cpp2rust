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
pub struct sched_param {
    pub sched_priority: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpu_set_t {
    pub __bits: [u64; 16],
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
pub unsafe fn pthread_getschedparam_0(
    mut thread: u64,
    mut policy: *mut i32,
    mut param: *mut sched_param,
) -> i32 {
    return libcc2rs::schedule_thread(
        thread,
        (0) != 0,
        &mut *(policy),
        &mut *(&mut (*param).sched_priority as *mut i32),
    );
}
pub unsafe fn pthread_setschedparam_1(
    mut thread: u64,
    mut policy: i32,
    mut param: *const sched_param,
) -> i32 {
    let mut priority: i32 = (*param).sched_priority;
    return libcc2rs::schedule_thread(
        thread,
        (1) != 0,
        &mut *(&mut policy as *mut i32),
        &mut *(&mut priority as *mut i32),
    );
}
pub unsafe fn pthread_attr_getschedparam_2(
    mut attr: *const ::libc::pthread_attr_t,
    mut param: *mut sched_param,
) -> i32 {
    return {
        let mut __tmp_0 = { attr as *mut ::libc::pthread_attr_t };
        let mut __tmp_1 = { &mut (*param).sched_priority as *mut i32 };
        let mut __param = ::std::mem::zeroed::<::libc::sched_param>();
        if (0) != 0 {
            __param.sched_priority = *(__tmp_1);
            return libcc2rs::c_api::pthread_attr_setschedparam(__tmp_0, &__param);
        }
        let __result = libcc2rs::c_api::pthread_attr_getschedparam(__tmp_0, &mut __param);
        *(__tmp_1) = __param.sched_priority;
        __result
    };
}
pub unsafe fn pthread_attr_setschedparam_3(
    mut attr: *mut ::libc::pthread_attr_t,
    mut param: *const sched_param,
) -> i32 {
    let mut priority: i32 = (*param).sched_priority;
    return {
        let mut __tmp_2 = { &mut priority as *mut i32 };
        let mut __param = ::std::mem::zeroed::<::libc::sched_param>();
        if (1) != 0 {
            __param.sched_priority = *(__tmp_2);
            return libcc2rs::c_api::pthread_attr_setschedparam(attr, &__param);
        }
        let __result = libcc2rs::c_api::pthread_attr_getschedparam(attr, &mut __param);
        *(__tmp_2) = __param.sched_priority;
        __result
    };
}
pub unsafe fn pthread_getaffinity_np_4(
    mut thread: u64,
    mut size: usize,
    mut cpus: *mut cpu_set_t,
) -> i32 {
    return {
        let __set =
            ::std::slice::from_raw_parts_mut((cpus as *mut ::libc::c_void).cast::<u8>(), size);
        libcc2rs::bind_thread(thread, (0) != 0, __set)
    };
}
pub unsafe fn pthread_setaffinity_np_5(
    mut thread: u64,
    mut size: usize,
    mut cpus: *const cpu_set_t,
) -> i32 {
    return {
        let __set =
            ::std::slice::from_raw_parts_mut((cpus as *mut ::libc::c_void).cast::<u8>(), size);
        libcc2rs::bind_thread(thread, (1) != 0, __set)
    };
}
pub static mut robust_6: libcc2rs::LazyStatic<::libc::pthread_mutex_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub static mut go_7: libcc2rs::LazyStatic<::libc::sem_t> =
    libcc2rs::LazyStatic::new(|| unsafe { std::mem::zeroed() });
pub unsafe fn die_8(mut a: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::pthread_mutex_lock(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6)) as *mut ::libc::pthread_mutex_t,
    );
    return a;
}
pub unsafe fn wait_go_9(mut a: *mut ::libc::c_void) -> *mut ::libc::c_void {
    libc::sem_wait(&raw mut (*libcc2rs::LazyStatic::get(&raw mut go_7)) as *mut ::libc::sem_t);
    return a;
}
pub unsafe fn after_10(mut c: i32, mut ms: i64) -> ::libc::timespec {
    let mut t: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(c, &mut t as *mut ::libc::timespec);
    t.tv_nsec += (ms) * (1000000_i64);
    t.tv_sec = ((t.tv_sec as i64) + ((t.tv_nsec) / (1000000000_i64))) as ::libc::time_t;
    t.tv_nsec %= 1000000000_i64;
    return t;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: ::libc::pthread_attr_t = std::mem::zeroed();
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut n: usize = 0_usize;
    let mut p: *mut ::libc::c_void = std::ptr::null_mut();
    let mut s: sched_param = sched_param { sched_priority: 0 };
    libc::pthread_attr_init(&mut a as *mut ::libc::pthread_attr_t);
    pthread_attr_getdetachstate_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (0_i32)) as i32,
    );
    pthread_attr_getguardsize_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut n as *mut usize,
    );
    libc::printf(
        (c" %zu".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
    pthread_attr_setguardsize_foreign(&mut a as *mut ::libc::pthread_attr_t, 0_usize);
    pthread_attr_getguardsize_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut n as *mut usize,
    );
    libc::printf(
        (c" %zu".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
    pthread_attr_getschedpolicy_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (0)) as i32,
        ((pthread_attr_setschedpolicy_foreign(&mut a as *mut ::libc::pthread_attr_t, 77))
            == (libc::EINVAL)) as i32,
    );
    pthread_attr_setschedpolicy_foreign(&mut a as *mut ::libc::pthread_attr_t, 1);
    pthread_attr_getschedpolicy_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (1)) as i32,
    );
    s.sched_priority = 200;
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((pthread_attr_setschedparam_3(
            &mut a as *mut ::libc::pthread_attr_t,
            (&raw mut s as *mut sched_param).cast_const(),
        )) == (libc::EINVAL)) as i32,
    );
    s.sched_priority = 20;
    pthread_attr_setschedparam_3(
        &mut a as *mut ::libc::pthread_attr_t,
        (&raw mut s as *mut sched_param).cast_const(),
    );
    s.sched_priority = 0;
    pthread_attr_getschedparam_2(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut s as *mut sched_param,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        s.sched_priority,
    );
    pthread_attr_getinheritsched_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    pthread_attr_setinheritsched_foreign(&mut a as *mut ::libc::pthread_attr_t, 1_i32);
    pthread_attr_getinheritsched_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (1_i32)) as i32,
    );
    pthread_attr_getscope_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
        ((pthread_attr_setscope_foreign(&mut a as *mut ::libc::pthread_attr_t, 1_i32))
            == (libc::ENOTSUP)) as i32,
    );
    {
        let ___stackaddr: *mut ::libc::c_void =
            (*libcc2rs::LazyStatic::get(&raw mut stack_11)).as_mut_ptr() as *mut ::libc::c_void;
        let ___stacksize: usize = ::std::mem::size_of::<[libc::c_char; 131072]>();
        pthread_attr_setstack_foreign(
            &mut a as *mut ::libc::pthread_attr_t,
            ___stackaddr,
            ___stacksize,
        )
    };
    pthread_attr_getstack_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut p as *mut *mut ::libc::c_void,
        &mut n as *mut usize,
    );
    libc::printf(
        (c" %d %zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((p) == ((*libcc2rs::LazyStatic::get(&raw mut stack_11)).as_mut_ptr()
            as *mut ::libc::c_void)) as i32,
        n,
    );
    libc::pthread_attr_destroy(&mut a as *mut ::libc::pthread_attr_t);
    let mut m: ::libc::pthread_mutexattr_t = std::mem::zeroed();
    libc::pthread_mutexattr_init(&mut m as *mut ::libc::pthread_mutexattr_t);
    pthread_mutexattr_gettype_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (0_i32)) as i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::pthread_mutexattr_settype(&mut m as *mut ::libc::pthread_mutexattr_t, 9))
            == (libc::EINVAL)) as i32,
    );
    libc::pthread_mutexattr_settype(&mut m as *mut ::libc::pthread_mutexattr_t, 1_i32);
    pthread_mutexattr_gettype_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (1_i32)) as i32,
    );
    pthread_mutexattr_setpshared_foreign(&mut m as *mut ::libc::pthread_mutexattr_t, 1_i32);
    pthread_mutexattr_getpshared_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    pthread_mutexattr_setprotocol_foreign(&mut m as *mut ::libc::pthread_mutexattr_t, 1_i32);
    pthread_mutexattr_getprotocol_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    pthread_mutexattr_getprioceiling_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    pthread_mutexattr_setprioceiling_foreign(&mut m as *mut ::libc::pthread_mutexattr_t, 50);
    pthread_mutexattr_getprioceiling_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut j as *mut i32,
    );
    libc::printf(
        (c" %d %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
        j,
        ((pthread_mutexattr_setprioceiling_foreign(&mut m as *mut ::libc::pthread_mutexattr_t, 0))
            == (libc::EINVAL)) as i32,
    );
    pthread_mutexattr_getrobust_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    pthread_mutexattr_setrobust_foreign(&mut m as *mut ::libc::pthread_mutexattr_t, 1_i32);
    pthread_mutexattr_getrobust_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut j as *mut i32,
    );
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
        j,
    );
    pthread_mutexattr_gettype_foreign(
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    libc::pthread_mutexattr_init(&mut m as *mut ::libc::pthread_mutexattr_t);
    pthread_mutexattr_setrobust_foreign(&mut m as *mut ::libc::pthread_mutexattr_t, 1_i32);
    libc::pthread_mutex_init(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6)) as *mut ::libc::pthread_mutex_t,
        (&raw mut m as *mut ::libc::pthread_mutexattr_t).cast_const(),
    );
    let mut t: u64 = 0_u64;
    libcc2rs::c_pthread_create_unsafe(
        &mut t as *mut u64,
        std::ptr::null(),
        Some(die_8 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void),
        std::ptr::null_mut(),
    );
    libc::pthread_join(t, std::ptr::null_mut());
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::pthread_mutex_lock(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        )) == (libc::EOWNERDEAD)) as i32,
    );
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_mutex_consistent_foreign(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        ),
        libc::pthread_mutex_unlock(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        ),
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::pthread_mutex_lock(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        ),
    );
    libc::pthread_mutex_unlock(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6)) as *mut ::libc::pthread_mutex_t,
    );
    libcc2rs::c_pthread_create_unsafe(
        &mut t as *mut u64,
        std::ptr::null(),
        Some(die_8 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void),
        std::ptr::null_mut(),
    );
    libc::pthread_join(t, std::ptr::null_mut());
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::pthread_mutex_trylock(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        )) == (libc::EOWNERDEAD)) as i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::pthread_mutex_unlock(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        ),
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::pthread_mutex_lock(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        )) == (libc::ENOTRECOVERABLE)) as i32,
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::pthread_mutex_destroy(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut robust_6))
                as *mut ::libc::pthread_mutex_t,
        ),
    );
    let mut rec: ::libc::pthread_mutex_t = libcc2rs::unsafe_mutex_of_kind(1);
    libc::printf(
        (c"%d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::pthread_mutex_lock(&mut rec as *mut ::libc::pthread_mutex_t),
        libc::pthread_mutex_lock(&mut rec as *mut ::libc::pthread_mutex_t),
    );
    libc::pthread_mutex_unlock(&mut rec as *mut ::libc::pthread_mutex_t);
    libc::pthread_mutex_unlock(&mut rec as *mut ::libc::pthread_mutex_t);
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((pthread_mutex_getprioceiling_foreign(
            (&raw mut rec as *mut ::libc::pthread_mutex_t).cast_const(),
            &mut i as *mut i32,
        )) == (libc::EINVAL)) as i32,
    );
    let mut r: ::libc::pthread_rwlockattr_t = std::mem::zeroed();
    pthread_rwlockattr_init_foreign(&mut r as *mut ::libc::pthread_rwlockattr_t);
    pthread_rwlockattr_getkind_np_foreign(
        (&raw mut r as *mut ::libc::pthread_rwlockattr_t).cast_const(),
        &mut i as *mut i32,
    );
    pthread_rwlockattr_setkind_np_foreign(&mut r as *mut ::libc::pthread_rwlockattr_t, 2_i32);
    pthread_rwlockattr_getkind_np_foreign(
        (&raw mut r as *mut ::libc::pthread_rwlockattr_t).cast_const(),
        &mut j as *mut i32,
    );
    libc::printf(
        (c"%d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
        j,
    );
    pthread_rwlockattr_setpshared_foreign(&mut r as *mut ::libc::pthread_rwlockattr_t, 1);
    pthread_rwlockattr_getpshared_foreign(
        (&raw mut r as *mut ::libc::pthread_rwlockattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    let mut l: ::libc::pthread_rwlock_t = std::mem::zeroed();
    libc::pthread_rwlock_init(
        &mut l as *mut ::libc::pthread_rwlock_t,
        (&raw mut r as *mut ::libc::pthread_rwlockattr_t).cast_const(),
    );
    pthread_rwlockattr_destroy_foreign(&mut r as *mut ::libc::pthread_rwlockattr_t);
    let mut w: ::libc::timespec = std::mem::zeroed();
    libc::pthread_rwlock_rdlock(&mut l as *mut ::libc::pthread_rwlock_t);
    w = after_10(libc::CLOCK_MONOTONIC, 20_i64);
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((pthread_rwlock_clockwrlock_foreign(
            &mut l as *mut ::libc::pthread_rwlock_t,
            libc::CLOCK_MONOTONIC,
            (&raw mut w as *mut ::libc::timespec).cast_const(),
        )) == (libc::ETIMEDOUT)) as i32,
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_rwlock_clockrdlock_foreign(
            &mut l as *mut ::libc::pthread_rwlock_t,
            libc::CLOCK_MONOTONIC,
            (&raw mut w as *mut ::libc::timespec).cast_const(),
        ),
    );
    libc::pthread_rwlock_unlock(&mut l as *mut ::libc::pthread_rwlock_t);
    libc::pthread_rwlock_unlock(&mut l as *mut ::libc::pthread_rwlock_t);
    libc::pthread_rwlock_destroy(&mut l as *mut ::libc::pthread_rwlock_t);
    let mut c: ::libc::pthread_condattr_t = std::mem::zeroed();
    libc::pthread_condattr_init(&mut c as *mut ::libc::pthread_condattr_t);
    pthread_condattr_getclock_foreign(
        (&raw mut c as *mut ::libc::pthread_condattr_t).cast_const(),
        &mut i as *mut i32,
    );
    pthread_condattr_setpshared_foreign(&mut c as *mut ::libc::pthread_condattr_t, 1);
    libc::pthread_condattr_setclock(
        &mut c as *mut ::libc::pthread_condattr_t,
        libc::CLOCK_MONOTONIC,
    );
    pthread_condattr_getclock_foreign(
        (&raw mut c as *mut ::libc::pthread_condattr_t).cast_const(),
        &mut j as *mut i32,
    );
    libc::printf(
        (c"%d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
        j,
    );
    pthread_condattr_getpshared_foreign(
        (&raw mut c as *mut ::libc::pthread_condattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    let mut v: ::libc::pthread_cond_t = std::mem::zeroed();
    libc::pthread_cond_init(
        &mut v as *mut ::libc::pthread_cond_t,
        (&raw mut c as *mut ::libc::pthread_condattr_t).cast_const(),
    );
    let mut q: ::libc::pthread_mutex_t = std::mem::zeroed();
    libc::pthread_mutex_lock(&mut q as *mut ::libc::pthread_mutex_t);
    w = after_10(libc::CLOCK_MONOTONIC, 20_i64);
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((libc::pthread_cond_timedwait(
            &mut v as *mut ::libc::pthread_cond_t,
            &mut q as *mut ::libc::pthread_mutex_t,
            (&raw mut w as *mut ::libc::timespec).cast_const(),
        )) == (libc::ETIMEDOUT)) as i32,
    );
    let mut b: ::libc::pthread_barrierattr_t = std::mem::zeroed();
    pthread_barrierattr_init_foreign(&mut b as *mut ::libc::pthread_barrierattr_t);
    pthread_barrierattr_setpshared_foreign(&mut b as *mut ::libc::pthread_barrierattr_t, 1);
    pthread_barrierattr_getpshared_foreign(
        (&raw mut b as *mut ::libc::pthread_barrierattr_t).cast_const(),
        &mut i as *mut i32,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        i,
    );
    pthread_barrierattr_destroy_foreign(&mut b as *mut ::libc::pthread_barrierattr_t);
    libc::sem_init(
        &raw mut (*libcc2rs::LazyStatic::get(&raw mut go_7)) as *mut ::libc::sem_t,
        0,
        0_u32,
    );
    w = after_10(libc::CLOCK_MONOTONIC, 20_i64);
    libc::printf(
        (c"%d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sem_clockwait_foreign(
            &raw mut (*libcc2rs::LazyStatic::get(&raw mut go_7)) as *mut ::libc::sem_t,
            libc::CLOCK_MONOTONIC,
            (&raw mut w as *mut ::libc::timespec).cast_const(),
        ),
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ETIMEDOUT)) as i32,
    );
    libcc2rs::c_pthread_create_unsafe(
        &mut t as *mut u64,
        std::ptr::null(),
        Some(wait_go_9 as unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void),
        (&raw mut (*libcc2rs::LazyStatic::get(&raw mut go_7)) as *mut ::libc::sem_t)
            as *mut ::libc::c_void,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((pthread_tryjoin_np_foreign(t, &mut p as *mut *mut ::libc::c_void)) == (libc::EBUSY))
            as i32,
    );
    w = after_10(libc::CLOCK_REALTIME, 20_i64);
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((pthread_timedjoin_np_foreign(
            t,
            &mut p as *mut *mut ::libc::c_void,
            (&raw mut w as *mut ::libc::timespec).cast_const(),
        )) == (libc::ETIMEDOUT)) as i32,
    );
    libc::sem_post(&raw mut (*libcc2rs::LazyStatic::get(&raw mut go_7)) as *mut ::libc::sem_t);
    w = after_10(libc::CLOCK_MONOTONIC, 5000_i64);
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_clockjoin_np_foreign(
            t,
            &mut p as *mut *mut ::libc::c_void,
            libc::CLOCK_MONOTONIC,
            (&raw mut w as *mut ::libc::timespec).cast_const(),
        ),
    );
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((p) == ((&raw mut (*libcc2rs::LazyStatic::get(&raw mut go_7)) as *mut ::libc::sem_t)
            as *mut ::libc::c_void)) as i32,
    );
    libc::printf(
        (c"%d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_setconcurrency_foreign(3),
        pthread_getconcurrency_foreign(),
    );
    pthread_getschedparam_0(
        libc::pthread_self(),
        &mut i as *mut i32,
        &mut s as *mut sched_param,
    );
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((i) == (0)) as i32,
        s.sched_priority,
    );
    s.sched_priority = 0;
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_setschedparam_1(
            libc::pthread_self(),
            0,
            (&raw mut s as *mut sched_param).cast_const(),
        ),
        ((pthread_setschedparam_1(
            libc::pthread_self(),
            99,
            (&raw mut s as *mut sched_param).cast_const(),
        )) == (libc::EINVAL)) as i32,
    );
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_setschedprio_foreign(libc::pthread_self(), 0),
    );
    let mut cpus: cpu_set_t = <cpu_set_t>::default();
    let mut one: cpu_set_t = <cpu_set_t>::default();
    {
        let _size: usize = ::std::mem::size_of::<cpu_set_t>();
        let _cpus: *mut cpu_set_t = &mut cpus as *mut cpu_set_t;
        pthread_getaffinity_np_4(libc::pthread_self(), _size, _cpus)
    };
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((__sched_cpucount_foreign(
            ::std::mem::size_of::<cpu_set_t>(),
            (&raw mut cpus as *mut cpu_set_t).cast_const(),
        )) > (0)) as i32,
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        {
            let mut __tmp_3 = { (&mut one as *mut cpu_set_t) as *mut ::libc::c_void };
            let byte_0 = (__tmp_3) as *mut u8;
            for offset in 0..(::std::mem::size_of::<cpu_set_t>()) {
                *byte_0.offset(offset as isize) = ('\0' as i32) as u8;
            }
            (__tmp_3)
        };
    }
    i = 0;
    'loop_: while !(({
        let mut __cpu: usize = (i) as usize;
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
        'for_body: {}
        i.prefix_inc();
    }
    ({
        let mut __cpu: usize = (i) as usize;
        if ((__cpu).wrapping_div(8_usize)) < (::std::mem::size_of::<cpu_set_t>()) {
            (*(((*(&mut one as *mut cpu_set_t)).__bits).as_mut_ptr()).offset(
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
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        {
            let _size: usize = ::std::mem::size_of::<cpu_set_t>();
            let _cpus: *const cpu_set_t = (&raw mut one as *mut cpu_set_t).cast_const();
            pthread_setaffinity_np_5(libc::pthread_self(), _size, _cpus)
        },
    );
    {
        let _size: usize = ::std::mem::size_of::<cpu_set_t>();
        let _cpus: *mut cpu_set_t = &mut cpus as *mut cpu_set_t;
        pthread_getaffinity_np_4(libc::pthread_self(), _size, _cpus)
    };
    libc::printf(
        (c" %d %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        __sched_cpucount_foreign(
            ::std::mem::size_of::<cpu_set_t>(),
            (&raw mut cpus as *mut cpu_set_t).cast_const(),
        ),
        (({
            let sa = core::slice::from_raw_parts(
                ((&mut cpus as *mut cpu_set_t) as *const ::libc::c_void) as *const u8,
                ::std::mem::size_of::<cpu_set_t>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&mut one as *mut cpu_set_t) as *const ::libc::c_void) as *const u8,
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
    let mut k: i32 = 0_i32;
    libc::printf(
        (c" %d".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        pthread_getcpuclockid_foreign(libc::pthread_self(), &mut k as *mut i32),
    );
    let mut z: ::libc::timespec = std::mem::zeroed();
    libc::printf(
        (c" %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::clock_gettime(k, &mut z as *mut ::libc::timespec),
    );
    pthread_getattr_default_np_foreign(&mut a as *mut ::libc::pthread_attr_t);
    libc::pthread_attr_setstacksize(
        &mut a as *mut ::libc::pthread_attr_t,
        ((1) << (20)) as usize,
    );
    pthread_setattr_default_np_foreign((&raw mut a as *mut ::libc::pthread_attr_t).cast_const());
    pthread_getattr_default_np_foreign(&mut a as *mut ::libc::pthread_attr_t);
    pthread_attr_getstacksize_foreign(
        (&raw mut a as *mut ::libc::pthread_attr_t).cast_const(),
        &mut n as *mut usize,
    );
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        n,
    );
    return 0;
}
static mut stack_11: libcc2rs::LazyStatic<[libc::c_char; 131072]> =
    libcc2rs::LazyStatic::new(|| unsafe { [0 as libc::c_char; 131072] });
::libcc2rs::foreign_function_unsafe!(pthread_attr_getdetachstate_foreign = pthread_attr_getdetachstate(a0: *const ::libc::pthread_attr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getguardsize_foreign = pthread_attr_getguardsize(a0: *const ::libc::pthread_attr_t , a1: *mut usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_setguardsize_foreign = pthread_attr_setguardsize(a0: *mut ::libc::pthread_attr_t , a1: usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getschedpolicy_foreign = pthread_attr_getschedpolicy(a0: *const ::libc::pthread_attr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_setschedpolicy_foreign = pthread_attr_setschedpolicy(a0: *mut ::libc::pthread_attr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getinheritsched_foreign = pthread_attr_getinheritsched(a0: *const ::libc::pthread_attr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_setinheritsched_foreign = pthread_attr_setinheritsched(a0: *mut ::libc::pthread_attr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getscope_foreign = pthread_attr_getscope(a0: *const ::libc::pthread_attr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_setscope_foreign = pthread_attr_setscope(a0: *mut ::libc::pthread_attr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_setstack_foreign = pthread_attr_setstack(a0: *mut ::libc::pthread_attr_t , a1: *mut ::libc::c_void , a2: usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getstack_foreign = pthread_attr_getstack(a0: *const ::libc::pthread_attr_t , a1: *mut *mut ::libc::c_void , a2: *mut usize , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_gettype_foreign = pthread_mutexattr_gettype(a0: *const ::libc::pthread_mutexattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_setpshared_foreign = pthread_mutexattr_setpshared(a0: *mut ::libc::pthread_mutexattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_getpshared_foreign = pthread_mutexattr_getpshared(a0: *const ::libc::pthread_mutexattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_setprotocol_foreign = pthread_mutexattr_setprotocol(a0: *mut ::libc::pthread_mutexattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_getprotocol_foreign = pthread_mutexattr_getprotocol(a0: *const ::libc::pthread_mutexattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_getprioceiling_foreign = pthread_mutexattr_getprioceiling(a0: *const ::libc::pthread_mutexattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_setprioceiling_foreign = pthread_mutexattr_setprioceiling(a0: *mut ::libc::pthread_mutexattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_getrobust_foreign = pthread_mutexattr_getrobust(a0: *const ::libc::pthread_mutexattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutexattr_setrobust_foreign = pthread_mutexattr_setrobust(a0: *mut ::libc::pthread_mutexattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutex_consistent_foreign = pthread_mutex_consistent(a0: *mut ::libc::pthread_mutex_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_mutex_getprioceiling_foreign = pthread_mutex_getprioceiling(a0: *const ::libc::pthread_mutex_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlockattr_init_foreign = pthread_rwlockattr_init(a0: *mut ::libc::pthread_rwlockattr_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlockattr_getkind_np_foreign = pthread_rwlockattr_getkind_np(a0: *const ::libc::pthread_rwlockattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlockattr_setkind_np_foreign = pthread_rwlockattr_setkind_np(a0: *mut ::libc::pthread_rwlockattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlockattr_setpshared_foreign = pthread_rwlockattr_setpshared(a0: *mut ::libc::pthread_rwlockattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlockattr_getpshared_foreign = pthread_rwlockattr_getpshared(a0: *const ::libc::pthread_rwlockattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlockattr_destroy_foreign = pthread_rwlockattr_destroy(a0: *mut ::libc::pthread_rwlockattr_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlock_clockwrlock_foreign = pthread_rwlock_clockwrlock(a0: *mut ::libc::pthread_rwlock_t , a1: i32 , a2: *const ::libc::timespec , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_rwlock_clockrdlock_foreign = pthread_rwlock_clockrdlock(a0: *mut ::libc::pthread_rwlock_t , a1: i32 , a2: *const ::libc::timespec , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_condattr_getclock_foreign = pthread_condattr_getclock(a0: *const ::libc::pthread_condattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_condattr_setpshared_foreign = pthread_condattr_setpshared(a0: *mut ::libc::pthread_condattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_condattr_getpshared_foreign = pthread_condattr_getpshared(a0: *const ::libc::pthread_condattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_barrierattr_init_foreign = pthread_barrierattr_init(a0: *mut ::libc::pthread_barrierattr_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_barrierattr_setpshared_foreign = pthread_barrierattr_setpshared(a0: *mut ::libc::pthread_barrierattr_t , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_barrierattr_getpshared_foreign = pthread_barrierattr_getpshared(a0: *const ::libc::pthread_barrierattr_t , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_barrierattr_destroy_foreign = pthread_barrierattr_destroy(a0: *mut ::libc::pthread_barrierattr_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(sem_clockwait_foreign = sem_clockwait(a0: *mut ::libc::sem_t , a1: i32 , a2: *const ::libc::timespec , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_tryjoin_np_foreign = pthread_tryjoin_np(a0: u64 , a1: *mut *mut ::libc::c_void , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_timedjoin_np_foreign = pthread_timedjoin_np(a0: u64 , a1: *mut *mut ::libc::c_void , a2: *const ::libc::timespec , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_clockjoin_np_foreign = pthread_clockjoin_np(a0: u64 , a1: *mut *mut ::libc::c_void , a2: i32 , a3: *const ::libc::timespec , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_setconcurrency_foreign = pthread_setconcurrency(a0: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_getconcurrency_foreign = pthread_getconcurrency() -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_setschedprio_foreign = pthread_setschedprio(a0: u64 , a1: i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(__sched_cpucount_foreign = __sched_cpucount(a0: usize , a1: *const cpu_set_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_getcpuclockid_foreign = pthread_getcpuclockid(a0: u64 , a1: *mut i32 , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_getattr_default_np_foreign = pthread_getattr_default_np(a0: *mut ::libc::pthread_attr_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_setattr_default_np_foreign = pthread_setattr_default_np(a0: *const ::libc::pthread_attr_t , ) -> i32 );
::libcc2rs::foreign_function_unsafe!(pthread_attr_getstacksize_foreign = pthread_attr_getstacksize(a0: *const ::libc::pthread_attr_t , a1: *mut usize , ) -> i32 );
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut robust_6);
    libcc2rs::LazyStatic::get(&raw mut go_7);
}
