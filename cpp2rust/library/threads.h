// -*- C -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// C11 7.26.
#ifndef _THREADS_H
#define _THREADS_H 1

#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdlib.h>
#include <time.h>

#pragma clang system_header
#ifndef __cplusplus
// A strictly conforming program doesn't get them from the headers.
int nanosleep(const struct timespec *, struct timespec *);
int pthread_mutexattr_settype(pthread_mutexattr_t *, int);
int pthread_mutex_timedlock(pthread_mutex_t *__restrict,
                            const struct timespec *__restrict);
#endif

// Not a system header, even if one includes it.
# 26 "threads.h"
#if (!defined(__STDC_VERSION__) || __STDC_VERSION__ <= 201710L) &&             \
    !defined(__cplusplus)
#define thread_local _Thread_local
#endif
#define TSS_DTOR_ITERATIONS 4
#define ONCE_FLAG_INIT PTHREAD_ONCE_INIT

#ifdef __linux__
#define CPP2RUST_MUTEX_RECURSIVE PTHREAD_MUTEX_RECURSIVE_NP
#else
#define CPP2RUST_MUTEX_RECURSIVE PTHREAD_MUTEX_RECURSIVE
#endif

typedef pthread_t thrd_t;
typedef pthread_mutex_t mtx_t;
typedef pthread_cond_t cnd_t;
typedef pthread_key_t tss_t;
typedef pthread_once_t once_flag;
typedef int (*thrd_start_t)(void *);
typedef void (*tss_dtor_t)(void *);

enum {
  thrd_success = 0,
  thrd_busy = 1,
  thrd_error = 2,
  thrd_nomem = 3,
  thrd_timedout = 4
};
enum { mtx_plain = 0, mtx_recursive = 1, mtx_timed = 2 };

static inline int cpp2rust_thrd_result(int error) {
  return error == 0           ? thrd_success
         : error == EBUSY     ? thrd_busy
         : error == ENOMEM    ? thrd_nomem
         : error == ETIMEDOUT ? thrd_timedout
                              : thrd_error;
}

// What a thread runs, and then its result, by the address of the object.
struct cpp2rust_thrd_start {
  thrd_start_t start;
  void *arg;
};
static inline void *cpp2rust_thrd_exit_value(int result) {
  int *value = (int *)malloc(sizeof(int));
  *value = result;
  return value;
}
static inline void *cpp2rust_thrd_run(void *arg) {
  struct cpp2rust_thrd_start *data = (struct cpp2rust_thrd_start *)arg;
  thrd_start_t start = data->start;
  void *start_arg = data->arg;
  free(data);
  return cpp2rust_thrd_exit_value(start(start_arg));
}

static inline int thrd_create(thrd_t *thread, thrd_start_t start, void *arg) {
  struct cpp2rust_thrd_start *data =
      (struct cpp2rust_thrd_start *)malloc(sizeof(struct cpp2rust_thrd_start));
  data->start = start;
  data->arg = arg;
  return cpp2rust_thrd_result(
      pthread_create(thread, NULL, cpp2rust_thrd_run, data));
}
static inline int thrd_equal(thrd_t a, thrd_t b) { return pthread_equal(a, b); }
static inline thrd_t thrd_current(void) { return pthread_self(); }
static inline int thrd_sleep(const struct timespec *time,
                             struct timespec *left) {
  return nanosleep(time, left);
}
static inline void thrd_yield(void) { sched_yield(); }
static inline void thrd_exit(int result) {
  pthread_exit(cpp2rust_thrd_exit_value(result));
}
static inline int thrd_detach(thrd_t thread) {
  return cpp2rust_thrd_result(pthread_detach(thread));
}
static inline int thrd_join(thrd_t thread, int *result) {
  void *value = NULL;
  int error = pthread_join(thread, &value);
  if (value != NULL) {
    if (result != NULL) {
      *result = *(int *)value;
    }
    free(value);
  }
  return cpp2rust_thrd_result(error);
}

static inline int mtx_init(mtx_t *mutex, int type) {
  pthread_mutexattr_t attr;
  pthread_mutexattr_init(&attr);
  if (type & mtx_recursive) {
    pthread_mutexattr_settype(&attr, CPP2RUST_MUTEX_RECURSIVE);
  }
  int error = pthread_mutex_init(mutex, &attr);
  pthread_mutexattr_destroy(&attr);
  return cpp2rust_thrd_result(error);
}
static inline int mtx_lock(mtx_t *mutex) {
  return cpp2rust_thrd_result(pthread_mutex_lock(mutex));
}
static inline int mtx_timedlock(mtx_t *mutex, const struct timespec *time) {
  return cpp2rust_thrd_result(pthread_mutex_timedlock(mutex, time));
}
static inline int mtx_trylock(mtx_t *mutex) {
  return cpp2rust_thrd_result(pthread_mutex_trylock(mutex));
}
static inline int mtx_unlock(mtx_t *mutex) {
  return cpp2rust_thrd_result(pthread_mutex_unlock(mutex));
}
static inline void mtx_destroy(mtx_t *mutex) { pthread_mutex_destroy(mutex); }

static inline void call_once(once_flag *flag, void (*function)(void)) {
  pthread_once(flag, function);
}

static inline int cnd_init(cnd_t *cond) {
  return cpp2rust_thrd_result(pthread_cond_init(cond, NULL));
}
static inline int cnd_signal(cnd_t *cond) {
  return cpp2rust_thrd_result(pthread_cond_signal(cond));
}
static inline int cnd_broadcast(cnd_t *cond) {
  return cpp2rust_thrd_result(pthread_cond_broadcast(cond));
}
static inline int cnd_wait(cnd_t *cond, mtx_t *mutex) {
  return cpp2rust_thrd_result(pthread_cond_wait(cond, mutex));
}
static inline int cnd_timedwait(cnd_t *cond, mtx_t *mutex,
                                const struct timespec *time) {
  return cpp2rust_thrd_result(pthread_cond_timedwait(cond, mutex, time));
}
static inline void cnd_destroy(cnd_t *cond) { pthread_cond_destroy(cond); }

static inline int tss_create(tss_t *key, tss_dtor_t destructor) {
  return cpp2rust_thrd_result(pthread_key_create(key, destructor));
}
static inline void *tss_get(tss_t key) { return pthread_getspecific(key); }
static inline int tss_set(tss_t key, void *value) {
  return cpp2rust_thrd_result(pthread_setspecific(key, value));
}
static inline void tss_delete(tss_t key) { pthread_key_delete(key); }
#endif
