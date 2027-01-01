// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn t1() -> PthreadMutex {
    Default::default()
}

fn t2() -> PthreadMutexAttr {
    Default::default()
}

fn t3() -> PthreadCond {
    Default::default()
}

fn t4() -> PthreadCondAttr {
    Default::default()
}

fn t5() -> PthreadAttr {
    Default::default()
}

fn t6() -> PthreadRwLock {
    Default::default()
}

fn t7() -> PthreadRwLockAttr {
    Default::default()
}

fn t8() -> PthreadBarrier {
    Default::default()
}

fn t9() -> PthreadBarrierAttr {
    Default::default()
}

fn t10() -> Semaphore {
    Default::default()
}

fn f1(a0: Ptr<u64>, a1: Ptr<PthreadAttr>, a2: FnPtr<fn(AnyPtr) -> AnyPtr>, a3: AnyPtr) -> i32 {
    libcc2rs::c_pthread_create(a0, a1, a2, a3)
}

fn f2(a0: u64, a1: Ptr<AnyPtr>) -> i32 {
    libcc2rs::c_pthread_join(a0, a1)
}

fn f3(a0: u64) -> i32 {
    libcc2rs::c_pthread_detach(a0)
}

fn f4() -> u64 {
    libcc2rs::thread_id()
}

fn f5(a0: u64, a1: u64) -> i32 {
    (a0 == a1) as i32
}

fn f6(a0: AnyPtr) {
    libcc2rs::c_pthread_exit(a0)
}

fn f7(a0: Ptr<PthreadMutex>, a1: Ptr<PthreadMutexAttr>) -> i32 {
    libcc2rs::c_pthread_mutex_init(a0, a1)
}

fn f8(a0: Ptr<PthreadMutex>) -> i32 {
    libcc2rs::c_pthread_mutex_destroy(a0)
}

fn f9(a0: Ptr<PthreadMutex>) -> i32 {
    libcc2rs::c_pthread_mutex_lock(a0)
}

fn f10(a0: Ptr<PthreadMutex>) -> i32 {
    libcc2rs::c_pthread_mutex_trylock(a0)
}

fn f11(a0: Ptr<PthreadMutex>) -> i32 {
    libcc2rs::c_pthread_mutex_unlock(a0)
}

fn f12(a0: Ptr<PthreadMutex>, a1: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_mutex_clocklock(a0, libc::CLOCK_REALTIME, a1)
}

fn f13(a0: Ptr<PthreadMutexAttr>) -> i32 {
    a0.write(Default::default());
    0
}

fn f14(a0: Ptr<PthreadMutexAttr>) -> i32 {
    0
}

fn f15(a0: Ptr<PthreadMutexAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_mutexattr_settype(a0, a1)
}

fn f16(a0: Ptr<PthreadCond>, a1: Ptr<PthreadCondAttr>) -> i32 {
    libcc2rs::c_pthread_cond_init(a0, a1)
}

fn f17(a0: Ptr<PthreadCond>) -> i32 {
    0
}

fn f18(a0: Ptr<PthreadCond>, a1: Ptr<PthreadMutex>) -> i32 {
    libcc2rs::c_pthread_cond_wait(a0, a1)
}

fn f19(a0: Ptr<PthreadCond>, a1: Ptr<PthreadMutex>, a2: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_cond_timedwait(a0, a1, a2)
}

fn f20(a0: Ptr<PthreadCond>) -> i32 {
    libcc2rs::c_pthread_cond_signal(a0)
}

fn f21(a0: Ptr<PthreadCond>) -> i32 {
    libcc2rs::c_pthread_cond_broadcast(a0)
}

fn f22(a0: Ptr<PthreadCondAttr>) -> i32 {
    a0.write(Default::default());
    0
}

fn f23(a0: Ptr<PthreadCondAttr>) -> i32 {
    0
}

fn f24(a0: Ptr<PthreadCondAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_condattr_setclock(a0, a1)
}

fn f25(a0: Ptr<i32>, a1: FnPtr<fn()>) -> i32 {
    libcc2rs::c_pthread_once(a0, a1)
}

fn f26(a0: Ptr<u32>, a1: FnPtr<fn(AnyPtr)>) -> i32 {
    libcc2rs::c_pthread_key_create(a0, a1)
}

fn f27(a0: u32) -> i32 {
    libcc2rs::c_pthread_key_delete(a0)
}

fn f28(a0: u32) -> AnyPtr {
    libcc2rs::c_pthread_getspecific(a0)
}

fn f29(a0: u32, a1: AnyPtr) -> i32 {
    libcc2rs::c_pthread_setspecific(a0, a1)
}

fn f30(a0: Ptr<PthreadRwLock>, a1: Ptr<PthreadRwLockAttr>) -> i32 {
    libcc2rs::c_pthread_rwlock_init(a0)
}

fn f31(a0: Ptr<PthreadRwLock>) -> i32 {
    0
}

fn f32(a0: Ptr<PthreadRwLock>) -> i32 {
    libcc2rs::c_pthread_rwlock_rdlock(a0)
}

fn f33(a0: Ptr<PthreadRwLock>) -> i32 {
    libcc2rs::c_pthread_rwlock_tryrdlock(a0)
}

fn f34(a0: Ptr<PthreadRwLock>) -> i32 {
    libcc2rs::c_pthread_rwlock_wrlock(a0)
}

fn f35(a0: Ptr<PthreadRwLock>) -> i32 {
    libcc2rs::c_pthread_rwlock_trywrlock(a0)
}

fn f36(a0: Ptr<PthreadRwLock>) -> i32 {
    libcc2rs::c_pthread_rwlock_unlock(a0)
}

fn f37(a0: Ptr<PthreadAttr>) -> i32 {
    a0.write(Default::default());
    0
}

fn f38(a0: Ptr<PthreadAttr>) -> i32 {
    0
}

fn f39(a0: Ptr<PthreadAttr>, a1: i32) -> i32 {
    libcc2rs::c_pthread_attr_setdetachstate(a0, a1)
}

fn f40(a0: Ptr<PthreadAttr>, a1: usize) -> i32 {
    libcc2rs::c_pthread_attr_setstacksize(a0, a1)
}

fn f41() -> i32 {
    libcc2rs::yield_turn();
    0
}

fn f42(a0: Ptr<Semaphore>, a1: i32, a2: u32) -> i32 {
    libcc2rs::c_sem_init(a0, a2)
}

fn f43(a0: Ptr<Semaphore>) -> i32 {
    0
}

fn f44(a0: Ptr<Semaphore>) -> i32 {
    libcc2rs::c_sem_wait(a0)
}

fn f45(a0: Ptr<Semaphore>) -> i32 {
    libcc2rs::c_sem_trywait(a0)
}

fn f46(a0: Ptr<Semaphore>) -> i32 {
    libcc2rs::c_sem_post(a0)
}

fn f47(a0: Ptr<Semaphore>, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_sem_getvalue(a0, a1)
}

fn f48(a0: Ptr<Semaphore>, a1: Ptr<Timespec>) -> i32 {
    libcc2rs::c_sem_timedwait(a0, a1)
}

fn f49(a0: Ptr<PthreadBarrier>, a1: Ptr<PthreadBarrierAttr>, a2: u32) -> i32 {
    libcc2rs::c_pthread_barrier_init(a0, a2)
}

fn f50(a0: Ptr<PthreadBarrier>) -> i32 {
    0
}

fn f51(a0: Ptr<PthreadBarrier>) -> i32 {
    libcc2rs::c_pthread_barrier_wait(a0)
}

fn f52(a0: Ptr<i32>, a1: i32) -> i32 {
    a0.write(0);
    0
}

fn f53(a0: Ptr<i32>) -> i32 {
    0
}

fn f54(a0: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_spin_lock(a0)
}

fn f55(a0: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_spin_trylock(a0)
}

fn f56(a0: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_spin_unlock(a0)
}

fn f57(a0: Ptr<PthreadRwLock>, a1: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_rwlock_timedrdlock(a0, a1)
}

fn f58(a0: Ptr<PthreadRwLock>, a1: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_rwlock_timedwrlock(a0, a1)
}

#[cfg(target_os = "linux")]
fn f59(a0: u64, a1: Ptr<i8>) -> i32 {
    libcc2rs::c_pthread_setname_np(a0, a1)
}

#[cfg(target_os = "linux")]
fn f60(a0: Ptr<PthreadCond>, a1: Ptr<PthreadMutex>, a2: i32, a3: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_cond_clockwait(a0, a1, a2, a3)
}

#[cfg(target_os = "linux")]
fn f61(a0: Ptr<PthreadMutex>, a1: i32, a2: Ptr<Timespec>) -> i32 {
    libcc2rs::c_pthread_mutex_clocklock(a0, a1, a2)
}

fn f62(a0: Ptr<PthreadAttr>, a1: Ptr<usize>) -> i32 {
    libcc2rs::c_pthread_attr_getstacksize(a0, a1)
}

fn f64(a0: u64, a1: Ptr<i8>, a2: usize) -> i32 {
    libcc2rs::c_pthread_getname_np(a0, a1, a2)
}

fn f65(a0: i32, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_setcancel(a0, a1, false)
}

fn f66(a0: i32, a1: Ptr<i32>) -> i32 {
    libcc2rs::c_pthread_setcancel(a0, a1, true)
}

fn f67() {
    libcc2rs::end_if_cancelled()
}

fn f68(a0: Ptr<i8>, a1: i32, va: Box<[VaArg]>) -> Ptr<Semaphore> {
    libcc2rs::c_sem_open(a0, a1, &va)
}

fn f69(a0: Ptr<Semaphore>) -> i32 {
    libcc2rs::c_sem_close(a0)
}

fn f70(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_sem_unlink(a0)
}

fn f71(a0: u64) -> i32 {
    libcc2rs::c_pthread_cancel(a0)
}

fn f72(a0: u64, a1: i32) -> i32 {
    libcc2rs::c_pthread_kill(a0, a1)
}

fn f63(a0: FnPtr<fn()>, a1: FnPtr<fn()>, a2: FnPtr<fn()>) -> i32 {
    libcc2rs::c_pthread_atfork(a0, a1, a2)
}

#[cfg(target_os = "linux")]
fn f73(a0: u64, a1: Ptr<PthreadAttr>) -> i32 {
    libcc2rs::c_pthread_getattr_np(a0, a1)
}
