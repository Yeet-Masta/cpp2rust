// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The cleanup handlers, which are those of variables, and the functions that
// take structures that the runtime doesn't know. Without a namespace.
#ifndef CPP2RUST_LIBRARY_PTHREAD_H
#define CPP2RUST_LIBRARY_PTHREAD_H

#define pthread_getschedparam(thread, policy, param)                           \
  __system_pthread_getschedparam(thread, policy, param)
#define pthread_setschedparam(thread, policy, param)                           \
  __system_pthread_setschedparam(thread, policy, param)
#define pthread_attr_getschedparam(attr, param)                                \
  __system_pthread_attr_getschedparam(attr, param)
#define pthread_attr_setschedparam(attr, param)                                \
  __system_pthread_attr_setschedparam(attr, param)
#define pthread_getaffinity_np(thread, size, cpus)                             \
  __system_pthread_getaffinity_np(thread, size, cpus)
#define pthread_setaffinity_np(thread, size, cpus)                             \
  __system_pthread_setaffinity_np(thread, size, cpus)
#define pthread_attr_setaffinity_np __system_pthread_attr_setaffinity_np
#define pthread_attr_getaffinity_np __system_pthread_attr_getaffinity_np
#define pthread_attr_setsigmask_np __system_pthread_attr_setsigmask_np
#define pthread_attr_getsigmask_np __system_pthread_attr_getsigmask_np
#include_next <pthread.h>
#undef pthread_attr_setaffinity_np
#undef pthread_attr_getaffinity_np
#undef pthread_attr_setsigmask_np
#undef pthread_attr_getsigmask_np
#undef pthread_getschedparam
#undef pthread_setschedparam
#undef pthread_attr_getschedparam
#undef pthread_attr_setschedparam
#undef pthread_getaffinity_np
#undef pthread_setaffinity_np

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// These set the values if sets isn't 0, and otherwise get them.
int __cpp2rust_schedparam(pthread_t thread, int sets, int *policy,
                          int *priority);
int __cpp2rust_affinity(pthread_t thread, int sets, size_t size, void *cpus);
int __cpp2rust_attr_priority(pthread_attr_t *attr, int sets, int *priority);
int __cpp2rust_attr_affinity(pthread_attr_t *attr, int sets, size_t size,
                             void *cpus);
// Returns whether there is one.
int __cpp2rust_attr_sigmask(pthread_attr_t *attr, int sets, int has_mask,
                            unsigned long *mask);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 57 "pthread.h"
struct __cpp2rust_cleanup {
  void (*__function)(void *);
  void *__arg;
  int __executes;
};

static inline void __cpp2rust_clean_up(struct __cpp2rust_cleanup *cleanup) {
  if (cleanup->__executes) {
    cleanup->__function(cleanup->__arg);
  }
}

#undef pthread_cleanup_push
#undef pthread_cleanup_pop
#define pthread_cleanup_push(function, arg)                                    \
  do {                                                                         \
  __attribute__((__cleanup__(                                                  \
      __cpp2rust_clean_up))) struct __cpp2rust_cleanup __cleanup = {           \
      (function), (arg), 1}
#define pthread_cleanup_pop(executes)                                          \
  __cleanup.__executes = (executes);                                           \
  }                                                                            \
  while (0)

#ifdef __cplusplus
extern "C" {
#endif
static inline int pthread_getschedparam(pthread_t thread, int *policy,
                                        struct sched_param *param) {
  return __cpp2rust_schedparam(thread, 0, policy, &param->sched_priority);
}

static inline int pthread_setschedparam(pthread_t thread, int policy,
                                        const struct sched_param *param) {
  int priority = param->sched_priority;
  return __cpp2rust_schedparam(thread, 1, &policy, &priority);
}

static inline int pthread_attr_getschedparam(const pthread_attr_t *attr,
                                             struct sched_param *param) {
  return __cpp2rust_attr_priority((pthread_attr_t *)attr, 0,
                                  &param->sched_priority);
}

static inline int pthread_attr_setschedparam(pthread_attr_t *attr,
                                             const struct sched_param *param) {
  int priority = param->sched_priority;
  return __cpp2rust_attr_priority(attr, 1, &priority);
}

#ifdef __USE_GNU
static inline int pthread_getaffinity_np(pthread_t thread, size_t size,
                                         cpu_set_t *cpus) {
  return __cpp2rust_affinity(thread, 0, size, cpus);
}

static inline int pthread_setaffinity_np(pthread_t thread, size_t size,
                                         const cpu_set_t *cpus) {
  return __cpp2rust_affinity(thread, 1, size, (void *)cpus);
}

static inline int pthread_attr_setaffinity_np(pthread_attr_t *attr, size_t size,
                                              const cpu_set_t *cpus) {
  return __cpp2rust_attr_affinity(attr, 1, size, (void *)cpus);
}

static inline int pthread_attr_getaffinity_np(const pthread_attr_t *attr,
                                              size_t size, cpu_set_t *cpus) {
  return __cpp2rust_attr_affinity((pthread_attr_t *)attr, 0, size, cpus);
}

static inline int pthread_attr_setsigmask_np(pthread_attr_t *attr,
                                             const __sigset_t *mask) {
  unsigned long bits = mask != 0 ? mask->__val[0] : 0;
  __cpp2rust_attr_sigmask(attr, 1, mask != 0, &bits);
  return 0;
}

static inline int pthread_attr_getsigmask_np(const pthread_attr_t *attr,
                                             __sigset_t *mask) {
  unsigned long bits = 0;
  // PTHREAD_ATTR_NO_SIGMASK_NP
  int error =
      __cpp2rust_attr_sigmask((pthread_attr_t *)attr, 0, 0, &bits) ? 0 : -1;
  *mask = (__sigset_t){};
  mask->__val[0] = bits;
  return error;
}
#endif
#ifdef __cplusplus
}
#endif
#endif
