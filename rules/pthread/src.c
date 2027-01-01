// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <pthread.h>
#include <sched.h>
#include <semaphore.h>
#include <signal.h>
#include <time.h>

typedef pthread_mutex_t t1;
typedef pthread_mutexattr_t t2;
typedef pthread_cond_t t3;
typedef pthread_condattr_t t4;
typedef pthread_attr_t t5;
typedef pthread_rwlock_t t6;
typedef pthread_rwlockattr_t t7;
typedef pthread_barrier_t t8;
typedef pthread_barrierattr_t t9;
typedef sem_t t10;

int f1(pthread_t *a0, const pthread_attr_t *a1, void *(*a2)(void *), void *a3) {
  return pthread_create(a0, a1, a2, a3);
}
int f2(pthread_t a0, void **a1) { return pthread_join(a0, a1); }
int f3(pthread_t a0) { return pthread_detach(a0); }
pthread_t f4(void) { return pthread_self(); }
int f5(pthread_t a0, pthread_t a1) { return pthread_equal(a0, a1); }
void f6(void *a0) { return pthread_exit(a0); }

int f7(pthread_mutex_t *a0, const pthread_mutexattr_t *a1) {
  return pthread_mutex_init(a0, a1);
}
int f8(pthread_mutex_t *a0) { return pthread_mutex_destroy(a0); }
int f9(pthread_mutex_t *a0) { return pthread_mutex_lock(a0); }
int f10(pthread_mutex_t *a0) { return pthread_mutex_trylock(a0); }
int f11(pthread_mutex_t *a0) { return pthread_mutex_unlock(a0); }
int f12(pthread_mutex_t *a0, const struct timespec *a1) {
  return pthread_mutex_timedlock(a0, a1);
}
int f13(pthread_mutexattr_t *a0) { return pthread_mutexattr_init(a0); }
int f14(pthread_mutexattr_t *a0) { return pthread_mutexattr_destroy(a0); }
int f15(pthread_mutexattr_t *a0, int a1) {
  return pthread_mutexattr_settype(a0, a1);
}

int f16(pthread_cond_t *a0, const pthread_condattr_t *a1) {
  return pthread_cond_init(a0, a1);
}
int f17(pthread_cond_t *a0) { return pthread_cond_destroy(a0); }
int f18(pthread_cond_t *a0, pthread_mutex_t *a1) {
  return pthread_cond_wait(a0, a1);
}
int f19(pthread_cond_t *a0, pthread_mutex_t *a1, const struct timespec *a2) {
  return pthread_cond_timedwait(a0, a1, a2);
}
int f20(pthread_cond_t *a0) { return pthread_cond_signal(a0); }
int f21(pthread_cond_t *a0) { return pthread_cond_broadcast(a0); }
int f22(pthread_condattr_t *a0) { return pthread_condattr_init(a0); }
int f23(pthread_condattr_t *a0) { return pthread_condattr_destroy(a0); }
int f24(pthread_condattr_t *a0, clockid_t a1) {
  return pthread_condattr_setclock(a0, a1);
}

int f25(pthread_once_t *a0, void (*a1)(void)) { return pthread_once(a0, a1); }

int f26(pthread_key_t *a0, void (*a1)(void *)) {
  return pthread_key_create(a0, a1);
}
int f27(pthread_key_t a0) { return pthread_key_delete(a0); }
void *f28(pthread_key_t a0) { return pthread_getspecific(a0); }
int f29(pthread_key_t a0, const void *a1) {
  return pthread_setspecific(a0, a1);
}

int f30(pthread_rwlock_t *a0, const pthread_rwlockattr_t *a1) {
  return pthread_rwlock_init(a0, a1);
}
int f31(pthread_rwlock_t *a0) { return pthread_rwlock_destroy(a0); }
int f32(pthread_rwlock_t *a0) { return pthread_rwlock_rdlock(a0); }
int f33(pthread_rwlock_t *a0) { return pthread_rwlock_tryrdlock(a0); }
int f34(pthread_rwlock_t *a0) { return pthread_rwlock_wrlock(a0); }
int f35(pthread_rwlock_t *a0) { return pthread_rwlock_trywrlock(a0); }
int f36(pthread_rwlock_t *a0) { return pthread_rwlock_unlock(a0); }

int f37(pthread_attr_t *a0) { return pthread_attr_init(a0); }
int f38(pthread_attr_t *a0) { return pthread_attr_destroy(a0); }
int f39(pthread_attr_t *a0, int a1) {
  return pthread_attr_setdetachstate(a0, a1);
}
int f40(pthread_attr_t *a0, size_t a1) {
  return pthread_attr_setstacksize(a0, a1);
}

int f41(void) { return sched_yield(); }

int f42(sem_t *a0, int a1, unsigned int a2) { return sem_init(a0, a1, a2); }
int f43(sem_t *a0) { return sem_destroy(a0); }
int f44(sem_t *a0) { return sem_wait(a0); }
int f45(sem_t *a0) { return sem_trywait(a0); }
int f46(sem_t *a0) { return sem_post(a0); }
int f47(sem_t *a0, int *a1) { return sem_getvalue(a0, a1); }
int f48(sem_t *a0, const struct timespec *a1) { return sem_timedwait(a0, a1); }

int f49(pthread_barrier_t *a0, const pthread_barrierattr_t *a1,
        unsigned int a2) {
  return pthread_barrier_init(a0, a1, a2);
}
int f50(pthread_barrier_t *a0) { return pthread_barrier_destroy(a0); }
int f51(pthread_barrier_t *a0) { return pthread_barrier_wait(a0); }

int f52(pthread_spinlock_t *a0, int a1) { return pthread_spin_init(a0, a1); }
int f53(pthread_spinlock_t *a0) { return pthread_spin_destroy(a0); }
int f54(pthread_spinlock_t *a0) { return pthread_spin_lock(a0); }
int f55(pthread_spinlock_t *a0) { return pthread_spin_trylock(a0); }
int f56(pthread_spinlock_t *a0) { return pthread_spin_unlock(a0); }

int f57(pthread_rwlock_t *a0, const struct timespec *a1) {
  return pthread_rwlock_timedrdlock(a0, a1);
}
int f58(pthread_rwlock_t *a0, const struct timespec *a1) {
  return pthread_rwlock_timedwrlock(a0, a1);
}

#ifdef __linux__
int f59(pthread_t a0, const char *a1) { return pthread_setname_np(a0, a1); }
int f60(pthread_cond_t *a0, pthread_mutex_t *a1, clockid_t a2,
        const struct timespec *a3) {
  return pthread_cond_clockwait(a0, a1, a2, a3);
}
int f61(pthread_mutex_t *a0, clockid_t a1, const struct timespec *a2) {
  return pthread_mutex_clocklock(a0, a1, a2);
}
#endif

int f62(const pthread_attr_t *a0, size_t *a1) {
  return pthread_attr_getstacksize(a0, a1);
}

int f64(pthread_t a0, char *a1, size_t a2) {
  return pthread_getname_np(a0, a1, a2);
}

int f65(int a0, int *a1) { return pthread_setcancelstate(a0, a1); }

int f66(int a0, int *a1) { return pthread_setcanceltype(a0, a1); }

void f67(void) { return pthread_testcancel(); }

sem_t *(*f68)(const char *, int, ...) = sem_open;

int f69(sem_t *a0) { return sem_close(a0); }

int f70(const char *a0) { return sem_unlink(a0); }

int f71(pthread_t a0) { return pthread_cancel(a0); }

int f72(pthread_t a0, int a1) { return pthread_kill(a0, a1); }

int f63(void (*a0)(void), void (*a1)(void), void (*a2)(void)) {
  return pthread_atfork(a0, a1, a2);
}

#ifdef __linux__
int f73(pthread_t a0, pthread_attr_t *a1) { return pthread_getattr_np(a0, a1); }
#endif
