// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<PthreadAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_attr_getdetachstate(a0, a1)
}

fn f2(a0: Ptr<PthreadAttr>, a1: Ptr<usize>) -> i32 {
    libcc2rs::c_pthread_attr_getguardsize(a0, a1)
}

fn f3(a0: Ptr<PthreadAttr>, a1: usize) -> i32 {
    libcc2rs::c_pthread_attr_setguardsize(a0, a1)
}

fn f4(a0: Ptr<PthreadAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_attr_getschedpolicy(a0, a1)
}

fn f5(a0: Ptr<PthreadAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_attr_setschedpolicy(a0, a1)
}

fn f6(a0: Ptr<PthreadAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_attr_getinheritsched(a0, a1)
}

fn f7(a0: Ptr<PthreadAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_attr_setinheritsched(a0, a1)
}

fn f8(a0: Ptr<PthreadAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_attr_getscope(a0, a1)
}

fn f9(a0: Ptr<PthreadAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_attr_setscope(a0, a1)
}

fn f10(a0: Ptr<PthreadAttr>, a1: Ptr<AnyPtr>, a2: Ptr<usize>) -> i32 {
    libcc2rs::c_pthread_attr_getstack(a0, a1, a2)
}

fn f11(a0: Ptr<PthreadAttr>, a1: AnyPtr, a2: usize) -> i32 {
    libcc2rs::c_pthread_attr_setstack(a0, a1, a2)
}

fn f12(a0: Ptr<PthreadMutexAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutexattr_gettype(a0, a1)
}

fn f13(a0: Ptr<PthreadMutexAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutexattr_getpshared(a0, a1)
}

fn f14(a0: Ptr<PthreadMutexAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_mutexattr_setpshared(a0, a1)
}

fn f15(a0: Ptr<PthreadMutexAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutexattr_getprotocol(a0, a1)
}

fn f16(a0: Ptr<PthreadMutexAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_mutexattr_setprotocol(a0, a1)
}

fn f17(a0: Ptr<PthreadMutexAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutexattr_getprioceiling(a0, a1)
}

fn f18(a0: Ptr<PthreadMutexAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_mutexattr_setprioceiling(a0, a1)
}

fn f19(a0: Ptr<PthreadMutex>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutex_getprioceiling(a0, a1)
}

fn f20(a0: Ptr<PthreadMutex>, a1: i32, a2: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutex_setprioceiling(a0, a1, a2)
}

fn f21(a0: Ptr<PthreadRwLockAttr>) -> i32 {
    libcc2rs::c_pthread_rwlockattr_init(a0)
}

fn f22(a0: Ptr<PthreadRwLockAttr>) -> i32 {
    libcc2rs::c_pthread_rwlockattr_destroy(a0)
}

fn f23(a0: Ptr<PthreadRwLockAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_rwlockattr_getpshared(a0, a1)
}

fn f24(a0: Ptr<PthreadRwLockAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_rwlockattr_setpshared(a0, a1)
}

fn f25(a0: Ptr<PthreadCondAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_condattr_getpshared(a0, a1)
}

fn f26(a0: Ptr<PthreadCondAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_condattr_setpshared(a0, a1)
}

fn f27(a0: Ptr<PthreadBarrierAttr>) -> i32 {
    libcc2rs::c_pthread_barrierattr_init(a0)
}

fn f28(a0: Ptr<PthreadBarrierAttr>) -> i32 {
    libcc2rs::c_pthread_barrierattr_destroy(a0)
}

fn f29(a0: Ptr<PthreadBarrierAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_barrierattr_getpshared(a0, a1)
}

fn f30(a0: Ptr<PthreadBarrierAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_barrierattr_setpshared(a0, a1)
}

fn f31() -> i32 {
    libcc2rs::c_pthread_getconcurrency()
}

fn f32(a0: i32) -> i32 {
    libcc2rs::c_pthread_setconcurrency(a0)
}

#[cfg(target_os = "linux")]
fn f33(a0: Ptr<PthreadCondAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_condattr_getclock(a0, a1)
}

#[cfg(target_os = "linux")]
fn f34(a0: Ptr<PthreadMutexAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_mutexattr_getrobust(a0, a1)
}

#[cfg(target_os = "linux")]
fn f35(a0: Ptr<PthreadMutexAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_mutexattr_setrobust(a0, a1)
}

#[cfg(target_os = "linux")]
fn f36(a0: Ptr<PthreadMutex>) -> i32 {
    libcc2rs::c_pthread_mutex_consistent(a0)
}

#[cfg(target_os = "linux")]
fn f37(a0: Ptr<PthreadRwLockAttr>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_rwlockattr_getkind_np(a0, a1)
}

#[cfg(target_os = "linux")]
fn f38(a0: Ptr<PthreadRwLockAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_rwlockattr_setkind_np(a0, a1)
}

#[cfg(target_os = "linux")]
fn f39(a0: Ptr<PthreadRwLock>, a1: i32, a2: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_rwlock_clockrdlock(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f40(a0: Ptr<PthreadRwLock>, a1: i32, a2: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_rwlock_clockwrlock(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f41(a0: Ptr<Semaphore>, a1: i32, a2: Ptr<Timespec>) -> i32 {
    libcc2rs::c_sem_clockwait(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f42(a0: u64, a1: Ptr<AnyPtr>) -> i32 {
    libcc2rs::c_pthread_tryjoin_np(a0, a1)
}

#[cfg(target_os = "linux")]
fn f43(a0: u64, a1: Ptr<AnyPtr>, a2: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_timedjoin_np(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f44(a0: u64, a1: Ptr<AnyPtr>, a2: i32, a3: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_clockjoin_np(a0, a1, a2, a3)
}

#[cfg(target_os = "linux")]
fn f45(a0: Ptr<PthreadAttr>) -> i32 {
    libcc2rs::c_pthread_getattr_default_np(a0)
}

#[cfg(target_os = "linux")]
fn f46(a0: Ptr<PthreadAttr>) -> i32 {
    libcc2rs::c_pthread_setattr_default_np(a0)
}

#[cfg(target_os = "linux")]
fn f47(a0: u64, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_getcpuclockid(a0, a1)
}

#[cfg(target_os = "linux")]
fn f100(a0: u64, a1: i32, a2: Ptr<i32>, a3: Ptr<i32>) -> i32 {
    let (mut __policy, mut __priority) = (a2.read(), a3.read());
    let __result = libcc2rs::with_native_thread(a0, |__thread| {
        libcc2rs::schedule_thread(__thread, a1 != 0, &mut __policy, &mut __priority)
    });
    a2.write(__policy);
    a3.write(__priority);
    __result
}

#[cfg(target_os = "linux")]
fn f101(a0: u64, a1: i32, a2: usize, a3: AnyPtr) -> i32 {
    a3.reinterpret_cast::<u8>().with_slice_mut(a2, |__set| {
        libcc2rs::with_native_thread(a0, |__thread| {
            libcc2rs::bind_thread(__thread, a1 != 0, __set)
        })
    })
}

#[cfg(target_os = "linux")]
fn f102(a0: Ptr<PthreadAttr>, a1: i32, a2: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_attr_priority(a0, a1 != 0, a2)
}

#[cfg(target_os = "linux")]
fn f103(a0: u64, a1: i32) -> i32 {
    libcc2rs::c_pthread_setschedprio(a0, a1)
}

#[cfg(target_os = "linux")]
fn f104(a0: Ptr<PthreadAttr>, a1: i32, a2: usize, a3: AnyPtr) -> i32 {
    libcc2rs::c_attr_affinity(a0, a1 != 0, a2, a3)
}

#[cfg(target_os = "linux")]
fn f105(a0: Ptr<PthreadAttr>, a1: i32, a2: i32, a3: Ptr<u64>) -> i32 {
    libcc2rs::c_attr_sigmask(a0, a1 != 0, a2 != 0, a3)
}

#[cfg(target_os = "linux")]
fn f106(a0: u64, a1: i32, a2: u64) -> i32 {
    libcc2rs::c_pthread_sigqueue(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f107(a0: Ptr<PthreadAttr>, a1: AnyPtr) -> i32 {
    libcc2rs::c_attr_set_address(a0, a1)
}

#[cfg(target_os = "linux")]
fn f108(a0: Ptr<PthreadAttr>, a1: Ptr<AnyPtr>) -> i32 {
    libcc2rs::c_attr_address(a0, a1)
}
