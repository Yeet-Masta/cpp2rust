// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The attributes of threads and locks, robust mutexes, timed joins and
// scheduling.
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <semaphore.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>
#include <unistd.h>
static pthread_mutex_t robust;
static sem_t go;
static void *die(void *a) {
  pthread_mutex_lock(&robust);
  return a;
}
static void *wait_go(void *a) {
  sem_wait(&go);
  return a;
}
static struct timespec after(clockid_t c, long ms) {
  struct timespec t;
  clock_gettime(c, &t);
  t.tv_nsec += ms * 1000000;
  t.tv_sec += t.tv_nsec / 1000000000;
  t.tv_nsec %= 1000000000;
  return t;
}
int main(void) {
  pthread_attr_t a;
  int i, j;
  size_t n;
  void *p;
  struct sched_param s = {0};
  pthread_attr_init(&a);
  pthread_attr_getdetachstate(&a, &i);
  printf("%d", i == PTHREAD_CREATE_JOINABLE);
  pthread_attr_getguardsize(&a, &n);
  printf(" %zu", n);
  pthread_attr_setguardsize(&a, 0);
  pthread_attr_getguardsize(&a, &n);
  printf(" %zu", n);
  pthread_attr_getschedpolicy(&a, &i);
  printf(" %d %d", i == SCHED_OTHER,
         pthread_attr_setschedpolicy(&a, 77) == EINVAL);
  pthread_attr_setschedpolicy(&a, SCHED_FIFO);
  pthread_attr_getschedpolicy(&a, &i);
  printf(" %d", i == SCHED_FIFO);
  s.sched_priority = 200;
  printf(" %d", pthread_attr_setschedparam(&a, &s) == EINVAL);
  s.sched_priority = 20;
  pthread_attr_setschedparam(&a, &s);
  s.sched_priority = 0;
  pthread_attr_getschedparam(&a, &s);
  printf(" %d", s.sched_priority);
  pthread_attr_getinheritsched(&a, &i);
  printf(" %d", i);
  pthread_attr_setinheritsched(&a, PTHREAD_EXPLICIT_SCHED);
  pthread_attr_getinheritsched(&a, &i);
  printf(" %d", i == PTHREAD_EXPLICIT_SCHED);
  pthread_attr_getscope(&a, &i);
  printf(" %d %d", i,
         pthread_attr_setscope(&a, PTHREAD_SCOPE_PROCESS) == ENOTSUP);
  static char stack[1 << 17];
  pthread_attr_setstack(&a, stack, sizeof stack);
  pthread_attr_getstack(&a, &p, &n);
  printf(" %d %zu\n", p == stack, n);
  pthread_attr_destroy(&a);
  pthread_mutexattr_t m;
  pthread_mutexattr_init(&m);
  pthread_mutexattr_gettype(&m, &i);
  printf("%d", i == PTHREAD_MUTEX_DEFAULT);
  printf(" %d", pthread_mutexattr_settype(&m, 9) == EINVAL);
  pthread_mutexattr_settype(&m, PTHREAD_MUTEX_RECURSIVE);
  pthread_mutexattr_gettype(&m, &i);
  printf(" %d", i == PTHREAD_MUTEX_RECURSIVE);
  pthread_mutexattr_setpshared(&m, PTHREAD_PROCESS_SHARED);
  pthread_mutexattr_getpshared(&m, &i);
  printf(" %d", i);
  pthread_mutexattr_setprotocol(&m, PTHREAD_PRIO_INHERIT);
  pthread_mutexattr_getprotocol(&m, &i);
  printf(" %d", i);
  pthread_mutexattr_getprioceiling(&m, &i);
  pthread_mutexattr_setprioceiling(&m, 50);
  pthread_mutexattr_getprioceiling(&m, &j);
  printf(" %d %d %d", i, j, pthread_mutexattr_setprioceiling(&m, 0) == EINVAL);
  pthread_mutexattr_getrobust(&m, &i);
  pthread_mutexattr_setrobust(&m, PTHREAD_MUTEX_ROBUST);
  pthread_mutexattr_getrobust(&m, &j);
  printf(" %d %d", i, j);
  pthread_mutexattr_gettype(&m, &i);
  printf(" %d\n", i);
  pthread_mutexattr_init(&m);
  pthread_mutexattr_setrobust(&m, PTHREAD_MUTEX_ROBUST);
  pthread_mutex_init(&robust, &m);
  pthread_t t;
  pthread_create(&t, 0, die, 0);
  pthread_join(t, 0);
  printf("%d", pthread_mutex_lock(&robust) == EOWNERDEAD);
  printf(" %d %d", pthread_mutex_consistent(&robust),
         pthread_mutex_unlock(&robust));
  printf(" %d", pthread_mutex_lock(&robust));
  pthread_mutex_unlock(&robust);
  pthread_create(&t, 0, die, 0);
  pthread_join(t, 0);
  printf(" %d", pthread_mutex_trylock(&robust) == EOWNERDEAD);
  printf(" %d", pthread_mutex_unlock(&robust));
  printf(" %d", pthread_mutex_lock(&robust) == ENOTRECOVERABLE);
  printf(" %d\n", pthread_mutex_destroy(&robust));
  pthread_mutex_t rec = PTHREAD_RECURSIVE_MUTEX_INITIALIZER_NP;
  printf("%d %d", pthread_mutex_lock(&rec), pthread_mutex_lock(&rec));
  pthread_mutex_unlock(&rec);
  pthread_mutex_unlock(&rec);
  printf(" %d\n", pthread_mutex_getprioceiling(&rec, &i) == EINVAL);
  pthread_rwlockattr_t r;
  pthread_rwlockattr_init(&r);
  pthread_rwlockattr_getkind_np(&r, &i);
  pthread_rwlockattr_setkind_np(&r,
                                PTHREAD_RWLOCK_PREFER_WRITER_NONRECURSIVE_NP);
  pthread_rwlockattr_getkind_np(&r, &j);
  printf("%d %d", i, j);
  pthread_rwlockattr_setpshared(&r, 1);
  pthread_rwlockattr_getpshared(&r, &i);
  printf(" %d", i);
  pthread_rwlock_t l;
  pthread_rwlock_init(&l, &r);
  pthread_rwlockattr_destroy(&r);
  struct timespec w;
  pthread_rwlock_rdlock(&l);
  w = after(CLOCK_MONOTONIC, 20);
  printf(" %d",
         pthread_rwlock_clockwrlock(&l, CLOCK_MONOTONIC, &w) == ETIMEDOUT);
  printf(" %d\n", pthread_rwlock_clockrdlock(&l, CLOCK_MONOTONIC, &w));
  pthread_rwlock_unlock(&l);
  pthread_rwlock_unlock(&l);
  pthread_rwlock_destroy(&l);
  pthread_condattr_t c;
  pthread_condattr_init(&c);
  pthread_condattr_getclock(&c, &i);
  pthread_condattr_setpshared(&c, 1);
  pthread_condattr_setclock(&c, CLOCK_MONOTONIC);
  pthread_condattr_getclock(&c, &j);
  printf("%d %d", i, j);
  pthread_condattr_getpshared(&c, &i);
  printf(" %d", i);
  pthread_cond_t v;
  pthread_cond_init(&v, &c);
  pthread_mutex_t q = PTHREAD_MUTEX_INITIALIZER;
  pthread_mutex_lock(&q);
  w = after(CLOCK_MONOTONIC, 20);
  printf(" %d\n", pthread_cond_timedwait(&v, &q, &w) == ETIMEDOUT);
  pthread_barrierattr_t b;
  pthread_barrierattr_init(&b);
  pthread_barrierattr_setpshared(&b, 1);
  pthread_barrierattr_getpshared(&b, &i);
  printf("%d\n", i);
  pthread_barrierattr_destroy(&b);
  sem_init(&go, 0, 0);
  w = after(CLOCK_MONOTONIC, 20);
  printf("%d", sem_clockwait(&go, CLOCK_MONOTONIC, &w));
  printf(" %d", errno == ETIMEDOUT);
  pthread_create(&t, 0, wait_go, &go);
  printf(" %d", pthread_tryjoin_np(t, &p) == EBUSY);
  w = after(CLOCK_REALTIME, 20);
  printf(" %d", pthread_timedjoin_np(t, &p, &w) == ETIMEDOUT);
  sem_post(&go);
  w = after(CLOCK_MONOTONIC, 5000);
  printf(" %d", pthread_clockjoin_np(t, &p, CLOCK_MONOTONIC, &w));
  printf(" %d\n", p == &go);
  printf("%d %d", pthread_setconcurrency(3), pthread_getconcurrency());
  pthread_getschedparam(pthread_self(), &i, &s);
  printf(" %d %d", i == SCHED_OTHER, s.sched_priority);
  s.sched_priority = 0;
  printf(" %d %d", pthread_setschedparam(pthread_self(), SCHED_OTHER, &s),
         pthread_setschedparam(pthread_self(), 99, &s) == EINVAL);
  printf(" %d", pthread_setschedprio(pthread_self(), 0));
  cpu_set_t cpus, one;
  pthread_getaffinity_np(pthread_self(), sizeof cpus, &cpus);
  printf(" %d", CPU_COUNT(&cpus) > 0);
  CPU_ZERO(&one);
  for (i = 0; !CPU_ISSET(i, &cpus); ++i) {
  }
  CPU_SET(i, &one);
  printf(" %d", pthread_setaffinity_np(pthread_self(), sizeof one, &one));
  pthread_getaffinity_np(pthread_self(), sizeof cpus, &cpus);
  printf(" %d %d", CPU_COUNT(&cpus), CPU_EQUAL(&cpus, &one));
  clockid_t k;
  printf(" %d", pthread_getcpuclockid(pthread_self(), &k));
  struct timespec z;
  printf(" %d\n", clock_gettime(k, &z));
  pthread_getattr_default_np(&a);
  pthread_attr_setstacksize(&a, 1 << 20);
  pthread_setattr_default_np(&a);
  pthread_getattr_default_np(&a);
  pthread_attr_getstacksize(&a, &n);
  printf("%zu\n", n);
  return 0;
}
