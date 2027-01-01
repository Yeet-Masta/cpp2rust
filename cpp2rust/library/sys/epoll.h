// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take a set of signals, without a namespace.
#ifndef CPP2RUST_LIBRARY_SYS_EPOLL_H
#define CPP2RUST_LIBRARY_SYS_EPOLL_H

#define epoll_pwait __system_epoll_pwait
#define epoll_pwait2 __system_epoll_pwait2
#include_next <sys/epoll.h>
#undef epoll_pwait
#undef epoll_pwait2

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// The time is in nanoseconds, or negative for none.
int __cpp2rust_epoll_pwait(int fd, void *events, int size, long time,
                           int has_set, unsigned long set);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 27 "sys/epoll.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline int epoll_pwait(int fd, struct epoll_event *events, int size,
                              int timeout, const __sigset_t *set) {
  return __cpp2rust_epoll_pwait(fd, events, size,
                                timeout < 0 ? -1 : timeout * 1000000L, set != 0,
                                set != 0 ? set->__val[0] : 0);
}

static inline int epoll_pwait2(int fd, struct epoll_event *events, int size,
                               const struct timespec *time,
                               const __sigset_t *set) {
  return __cpp2rust_epoll_pwait(
      fd, events, size,
      time != 0 ? time->tv_sec * 1000000000L + time->tv_nsec : -1, set != 0,
      set != 0 ? set->__val[0] : 0);
}
#ifdef __cplusplus
}
#endif
#endif
