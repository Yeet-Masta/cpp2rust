// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::pthread_mutex_t {
    std::mem::zeroed()
}

unsafe fn t2() -> ::libc::pthread_mutexattr_t {
    std::mem::zeroed()
}

unsafe fn t3() -> ::libc::pthread_cond_t {
    std::mem::zeroed()
}

unsafe fn t4() -> ::libc::pthread_condattr_t {
    std::mem::zeroed()
}

unsafe fn t5() -> ::libc::pthread_attr_t {
    std::mem::zeroed()
}

unsafe fn t6() -> ::libc::pthread_rwlock_t {
    std::mem::zeroed()
}

unsafe fn t7() -> ::libc::pthread_rwlockattr_t {
    std::mem::zeroed()
}

unsafe fn t8() -> ::libc::pthread_barrier_t {
    std::mem::zeroed()
}

unsafe fn t9() -> ::libc::pthread_barrierattr_t {
    std::mem::zeroed()
}

unsafe fn t10() -> ::libc::sem_t {
    std::mem::zeroed()
}

unsafe fn f1(
    a0: *mut ::libc::pthread_t,
    a1: *const ::libc::pthread_attr_t,
    a2: Option<unsafe fn(*mut ::libc::c_void) -> *mut ::libc::c_void>,
    a3: *mut ::libc::c_void,
) -> i32 {
    libcc2rs::c_pthread_create_unsafe(a0, a1, a2, a3)
}

unsafe fn f2(a0: libc::pthread_t, a1: *mut *mut ::libc::c_void) -> i32 {
    libc::pthread_join(a0, a1)
}

unsafe fn f3(a0: libc::pthread_t) -> i32 {
    libc::pthread_detach(a0)
}

unsafe fn f4() -> libc::pthread_t {
    libc::pthread_self()
}

unsafe fn f5(a0: libc::pthread_t, a1: libc::pthread_t) -> i32 {
    libc::pthread_equal(a0, a1)
}

fn f6(a0: *mut ::libc::c_void) {
    libcc2rs::c_pthread_exit_unsafe(a0)
}

unsafe fn f7(a0: *mut ::libc::pthread_mutex_t, a1: *const ::libc::pthread_mutexattr_t) -> i32 {
    libc::pthread_mutex_init(a0, a1)
}

unsafe fn f8(a0: *mut ::libc::pthread_mutex_t) -> i32 {
    libc::pthread_mutex_destroy(a0)
}

unsafe fn f9(a0: *mut ::libc::pthread_mutex_t) -> i32 {
    libc::pthread_mutex_lock(a0)
}

unsafe fn f10(a0: *mut ::libc::pthread_mutex_t) -> i32 {
    libc::pthread_mutex_trylock(a0)
}

unsafe fn f11(a0: *mut ::libc::pthread_mutex_t) -> i32 {
    libc::pthread_mutex_unlock(a0)
}

unsafe fn f12(a0: *mut ::libc::pthread_mutex_t, a1: *const ::libc::timespec) -> i32 {
    libc::pthread_mutex_timedlock(a0, a1)
}

unsafe fn f13(a0: *mut ::libc::pthread_mutexattr_t) -> i32 {
    libc::pthread_mutexattr_init(a0)
}

unsafe fn f14(a0: *mut ::libc::pthread_mutexattr_t) -> i32 {
    libc::pthread_mutexattr_destroy(a0)
}

unsafe fn f15(a0: *mut ::libc::pthread_mutexattr_t, a1: i32) -> i32 {
    libc::pthread_mutexattr_settype(a0, a1)
}

unsafe fn f16(a0: *mut ::libc::pthread_cond_t, a1: *const ::libc::pthread_condattr_t) -> i32 {
    libc::pthread_cond_init(a0, a1)
}

unsafe fn f17(a0: *mut ::libc::pthread_cond_t) -> i32 {
    libc::pthread_cond_destroy(a0)
}

unsafe fn f18(a0: *mut ::libc::pthread_cond_t, a1: *mut ::libc::pthread_mutex_t) -> i32 {
    libc::pthread_cond_wait(a0, a1)
}

unsafe fn f19(
    a0: *mut ::libc::pthread_cond_t,
    a1: *mut ::libc::pthread_mutex_t,
    a2: *const ::libc::timespec,
) -> i32 {
    libc::pthread_cond_timedwait(a0, a1, a2)
}

unsafe fn f20(a0: *mut ::libc::pthread_cond_t) -> i32 {
    libc::pthread_cond_signal(a0)
}

unsafe fn f21(a0: *mut ::libc::pthread_cond_t) -> i32 {
    libc::pthread_cond_broadcast(a0)
}

unsafe fn f22(a0: *mut ::libc::pthread_condattr_t) -> i32 {
    libc::pthread_condattr_init(a0)
}

unsafe fn f23(a0: *mut ::libc::pthread_condattr_t) -> i32 {
    libc::pthread_condattr_destroy(a0)
}

unsafe fn f24(a0: *mut ::libc::pthread_condattr_t, a1: libc::clockid_t) -> i32 {
    libc::pthread_condattr_setclock(a0, a1)
}

unsafe fn f25(a0: *mut ::libc::pthread_once_t, a1: Option<unsafe fn()>) -> i32 {
    libc::pthread_once(a0, std::mem::transmute(a1))
}

unsafe fn f26(a0: *mut ::libc::pthread_key_t, a1: Option<unsafe fn(*mut ::libc::c_void)>) -> i32 {
    libc::pthread_key_create(
        a0,
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*mut ::libc::c_void)>,
        >(a1),
    )
}

unsafe fn f27(a0: libc::pthread_key_t) -> i32 {
    libc::pthread_key_delete(a0)
}

unsafe fn f28(a0: libc::pthread_key_t) -> *mut ::libc::c_void {
    libc::pthread_getspecific(a0)
}

unsafe fn f29(a0: libc::pthread_key_t, a1: *const ::libc::c_void) -> i32 {
    libc::pthread_setspecific(a0, a1)
}

unsafe fn f30(a0: *mut ::libc::pthread_rwlock_t, a1: *const ::libc::pthread_rwlockattr_t) -> i32 {
    libc::pthread_rwlock_init(a0, a1)
}

unsafe fn f31(a0: *mut ::libc::pthread_rwlock_t) -> i32 {
    libc::pthread_rwlock_destroy(a0)
}

unsafe fn f32(a0: *mut ::libc::pthread_rwlock_t) -> i32 {
    libc::pthread_rwlock_rdlock(a0)
}

unsafe fn f33(a0: *mut ::libc::pthread_rwlock_t) -> i32 {
    libc::pthread_rwlock_tryrdlock(a0)
}

unsafe fn f34(a0: *mut ::libc::pthread_rwlock_t) -> i32 {
    libc::pthread_rwlock_wrlock(a0)
}

unsafe fn f35(a0: *mut ::libc::pthread_rwlock_t) -> i32 {
    libc::pthread_rwlock_trywrlock(a0)
}

unsafe fn f36(a0: *mut ::libc::pthread_rwlock_t) -> i32 {
    libc::pthread_rwlock_unlock(a0)
}

unsafe fn f37(a0: *mut ::libc::pthread_attr_t) -> i32 {
    libc::pthread_attr_init(a0)
}

unsafe fn f38(a0: *mut ::libc::pthread_attr_t) -> i32 {
    libc::pthread_attr_destroy(a0)
}

unsafe fn f39(a0: *mut ::libc::pthread_attr_t, a1: i32) -> i32 {
    libc::pthread_attr_setdetachstate(a0, a1)
}

unsafe fn f40(a0: *mut ::libc::pthread_attr_t, a1: usize) -> i32 {
    libc::pthread_attr_setstacksize(a0, a1)
}

unsafe fn f41() -> i32 {
    libc::sched_yield()
}

unsafe fn f42(a0: *mut ::libc::sem_t, a1: i32, a2: u32) -> i32 {
    libc::sem_init(a0, a1, a2)
}

unsafe fn f43(a0: *mut ::libc::sem_t) -> i32 {
    libc::sem_destroy(a0)
}

unsafe fn f44(a0: *mut ::libc::sem_t) -> i32 {
    libc::sem_wait(a0)
}

unsafe fn f45(a0: *mut ::libc::sem_t) -> i32 {
    libc::sem_trywait(a0)
}

unsafe fn f46(a0: *mut ::libc::sem_t) -> i32 {
    libc::sem_post(a0)
}

unsafe fn f47(a0: *mut ::libc::sem_t, a1: *mut i32) -> i32 {
    libc::sem_getvalue(a0, a1)
}

unsafe fn f48(a0: *mut ::libc::sem_t, a1: *const ::libc::timespec) -> i32 {
    libc::sem_timedwait(a0, a1)
}

unsafe fn f49(
    a0: *mut ::libc::pthread_barrier_t,
    a1: *const ::libc::pthread_barrierattr_t,
    a2: u32,
) -> i32 {
    libc::pthread_barrier_init(a0, a1, a2)
}

unsafe fn f50(a0: *mut ::libc::pthread_barrier_t) -> i32 {
    libc::pthread_barrier_destroy(a0)
}

unsafe fn f51(a0: *mut ::libc::pthread_barrier_t) -> i32 {
    libc::pthread_barrier_wait(a0)
}

unsafe fn f52(a0: *mut ::libc::pthread_spinlock_t, a1: i32) -> i32 {
    libc::pthread_spin_init(a0, a1)
}

unsafe fn f53(a0: *mut ::libc::pthread_spinlock_t) -> i32 {
    libc::pthread_spin_destroy(a0)
}

unsafe fn f54(a0: *mut ::libc::pthread_spinlock_t) -> i32 {
    libc::pthread_spin_lock(a0)
}

unsafe fn f55(a0: *mut ::libc::pthread_spinlock_t) -> i32 {
    libc::pthread_spin_trylock(a0)
}

unsafe fn f56(a0: *mut ::libc::pthread_spinlock_t) -> i32 {
    libc::pthread_spin_unlock(a0)
}

unsafe fn f57(a0: *mut ::libc::pthread_rwlock_t, a1: *const ::libc::timespec) -> i32 {
    libcc2rs::c_pthread_rwlock_timedrdlock_unsafe(a0, a1)
}

unsafe fn f58(a0: *mut ::libc::pthread_rwlock_t, a1: *const ::libc::timespec) -> i32 {
    libcc2rs::c_pthread_rwlock_timedwrlock_unsafe(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f59(a0: libc::pthread_t, a1: *const libc::c_char) -> i32 {
    libc::pthread_setname_np(a0, a1)
}

#[cfg(target_os = "linux")]
unsafe fn f60(
    a0: *mut ::libc::pthread_cond_t,
    a1: *mut ::libc::pthread_mutex_t,
    a2: libc::clockid_t,
    a3: *const ::libc::timespec,
) -> i32 {
    libcc2rs::c_pthread_cond_clockwait_unsafe(a0, a1, a2, a3)
}

#[cfg(target_os = "linux")]
unsafe fn f61(
    a0: *mut ::libc::pthread_mutex_t,
    a1: libc::clockid_t,
    a2: *const ::libc::timespec,
) -> i32 {
    libcc2rs::c_pthread_mutex_clocklock_unsafe(a0, a1, a2)
}

unsafe fn f63(a0: Option<unsafe fn()>, a1: Option<unsafe fn()>, a2: Option<unsafe fn()>) -> i32 {
    libcc2rs::unsafe_atfork::pthread_atfork(a0, a1, a2)
}

unsafe fn f65(a0: i32, a1: *mut i32) -> i32 {
    libcc2rs::c_pthread_setcancelstate_unsafe(a0, a1)
}

fn f67() {
    libcc2rs::c_pthread_testcancel_unsafe()
}

unsafe extern "C" {
    fn f68(a0: *const i8, a1: i32, ...) -> *mut ::libc::sem_t;
}

unsafe fn f71(a0: libc::pthread_t) -> i32 {
    libcc2rs::c_pthread_cancel_unsafe(a0)
}

#[cfg(target_os = "linux")]
unsafe fn f73(a0: ::libc::pthread_t, a1: *mut ::libc::pthread_attr_t) -> i32 {
    ::libc::pthread_getattr_np(a0, a1)
}
