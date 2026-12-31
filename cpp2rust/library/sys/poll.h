// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// ppoll takes a sigset_t, whose translation the runtime doesn't know. Without a
// namespace.
#ifndef CPP2RUST_LIBRARY_SYS_POLL_H
#define CPP2RUST_LIBRARY_SYS_POLL_H

#define ppoll(fds, count, time, set) __system_ppoll(fds, count, time, set)
#include_next <sys/poll.h>
#undef ppoll

#ifdef __USE_GNU
#include <bits/types/struct_timespec.h>

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// There is a set if has_set is 1.
int __cpp2rust_ppoll(struct pollfd *fds, nfds_t count,
                     const struct timespec *time, int has_set,
                     unsigned long set);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 30 "sys/poll.h"
static inline int ppoll(struct pollfd *fds, nfds_t count,
                        const struct timespec *time, const __sigset_t *set) {
  return __cpp2rust_ppoll(fds, count, time, set != 0, set ? set->__val[0] : 0);
}
#endif
#endif
