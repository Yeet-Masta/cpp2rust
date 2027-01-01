// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <pthread.h>
#include <semaphore.h>
#include <signal.h>
#include <time.h>

int f1(const pthread_attr_t *a0, int *a1) {
  return pthread_attr_getdetachstate(a0, a1);
}

int f2(const pthread_attr_t *a0, size_t *a1) {
  return pthread_attr_getguardsize(a0, a1);
}

int f3(pthread_attr_t *a0, size_t a1) {
  return pthread_attr_setguardsize(a0, a1);
}

int f4(const pthread_attr_t *a0, int *a1) {
  return pthread_attr_getschedpolicy(a0, a1);
}

int f5(pthread_attr_t *a0, int a1) {
  return pthread_attr_setschedpolicy(a0, a1);
}

int f6(const pthread_attr_t *a0, int *a1) {
  return pthread_attr_getinheritsched(a0, a1);
}

int f7(pthread_attr_t *a0, int a1) {
  return pthread_attr_setinheritsched(a0, a1);
}

int f8(const pthread_attr_t *a0, int *a1) {
  return pthread_attr_getscope(a0, a1);
}

int f9(pthread_attr_t *a0, int a1) { return pthread_attr_setscope(a0, a1); }

int f10(const pthread_attr_t *a0, void **a1, size_t *a2) {
  return pthread_attr_getstack(a0, a1, a2);
}

int f11(pthread_attr_t *a0, void *a1, size_t a2) {
  return pthread_attr_setstack(a0, a1, a2);
}

int f12(const pthread_mutexattr_t *a0, int *a1) {
  return pthread_mutexattr_gettype(a0, a1);
}

int f13(const pthread_mutexattr_t *a0, int *a1) {
  return pthread_mutexattr_getpshared(a0, a1);
}

int f14(pthread_mutexattr_t *a0, int a1) {
  return pthread_mutexattr_setpshared(a0, a1);
}

int f15(const pthread_mutexattr_t *a0, int *a1) {
  return pthread_mutexattr_getprotocol(a0, a1);
}

int f16(pthread_mutexattr_t *a0, int a1) {
  return pthread_mutexattr_setprotocol(a0, a1);
}

int f17(const pthread_mutexattr_t *a0, int *a1) {
  return pthread_mutexattr_getprioceiling(a0, a1);
}

int f18(pthread_mutexattr_t *a0, int a1) {
  return pthread_mutexattr_setprioceiling(a0, a1);
}

int f19(const pthread_mutex_t *a0, int *a1) {
  return pthread_mutex_getprioceiling(a0, a1);
}

int f20(pthread_mutex_t *a0, int a1, int *a2) {
  return pthread_mutex_setprioceiling(a0, a1, a2);
}

int f21(pthread_rwlockattr_t *a0) { return pthread_rwlockattr_init(a0); }

int f22(pthread_rwlockattr_t *a0) { return pthread_rwlockattr_destroy(a0); }

int f23(const pthread_rwlockattr_t *a0, int *a1) {
  return pthread_rwlockattr_getpshared(a0, a1);
}

int f24(pthread_rwlockattr_t *a0, int a1) {
  return pthread_rwlockattr_setpshared(a0, a1);
}

int f25(const pthread_condattr_t *a0, int *a1) {
  return pthread_condattr_getpshared(a0, a1);
}

int f26(pthread_condattr_t *a0, int a1) {
  return pthread_condattr_setpshared(a0, a1);
}

int f27(pthread_barrierattr_t *a0) { return pthread_barrierattr_init(a0); }

int f28(pthread_barrierattr_t *a0) { return pthread_barrierattr_destroy(a0); }

int f29(const pthread_barrierattr_t *a0, int *a1) {
  return pthread_barrierattr_getpshared(a0, a1);
}

int f30(pthread_barrierattr_t *a0, int a1) {
  return pthread_barrierattr_setpshared(a0, a1);
}

int f31(void) { return pthread_getconcurrency(); }

int f32(int a0) { return pthread_setconcurrency(a0); }

#ifdef __linux__
int f33(const pthread_condattr_t *a0, clockid_t *a1) {
  return pthread_condattr_getclock(a0, a1);
}

int f34(const pthread_mutexattr_t *a0, int *a1) {
  return pthread_mutexattr_getrobust(a0, a1);
}

int f35(pthread_mutexattr_t *a0, int a1) {
  return pthread_mutexattr_setrobust(a0, a1);
}

int f36(pthread_mutex_t *a0) { return pthread_mutex_consistent(a0); }

int f37(const pthread_rwlockattr_t *a0, int *a1) {
  return pthread_rwlockattr_getkind_np(a0, a1);
}

int f38(pthread_rwlockattr_t *a0, int a1) {
  return pthread_rwlockattr_setkind_np(a0, a1);
}

int f39(pthread_rwlock_t *a0, clockid_t a1, const struct timespec *a2) {
  return pthread_rwlock_clockrdlock(a0, a1, a2);
}

int f40(pthread_rwlock_t *a0, clockid_t a1, const struct timespec *a2) {
  return pthread_rwlock_clockwrlock(a0, a1, a2);
}

int f41(sem_t *a0, clockid_t a1, const struct timespec *a2) {
  return sem_clockwait(a0, a1, a2);
}

int f42(pthread_t a0, void **a1) { return pthread_tryjoin_np(a0, a1); }

int f43(pthread_t a0, void **a1, const struct timespec *a2) {
  return pthread_timedjoin_np(a0, a1, a2);
}

int f44(pthread_t a0, void **a1, clockid_t a2, const struct timespec *a3) {
  return pthread_clockjoin_np(a0, a1, a2, a3);
}

int f45(pthread_attr_t *a0) { return pthread_getattr_default_np(a0); }

int f46(const pthread_attr_t *a0) { return pthread_setattr_default_np(a0); }

int f47(pthread_t a0, clockid_t *a1) { return pthread_getcpuclockid(a0, a1); }

int f100(pthread_t a0, int a1, int *a2, int *a3) {
  return __cpp2rust_schedparam(a0, a1, a2, a3);
}

int f101(pthread_t a0, int a1, size_t a2, void *a3) {
  return __cpp2rust_affinity(a0, a1, a2, a3);
}

int f102(pthread_attr_t *a0, int a1, int *a2) {
  return __cpp2rust_attr_priority(a0, a1, a2);
}

int f103(pthread_t a0, int a1) { return pthread_setschedprio(a0, a1); }

int f104(pthread_attr_t *a0, int a1, size_t a2, void *a3) {
  return __cpp2rust_attr_affinity(a0, a1, a2, a3);
}

int f105(pthread_attr_t *a0, int a1, int a2, unsigned long *a3) {
  return __cpp2rust_attr_sigmask(a0, a1, a2, a3);
}

int f106(unsigned long a0, int a1, unsigned long a2) {
  return __cpp2rust_pthread_sigqueue(a0, a1, a2);
}

int f107(pthread_attr_t *a0, void *a1) {
  return pthread_attr_setstackaddr(a0, a1);
}

int f108(const pthread_attr_t *a0, void **a1) {
  return pthread_attr_getstackaddr(a0, a1);
}
#endif
