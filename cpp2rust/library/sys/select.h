// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// pselect takes a sigset_t, whose translation the runtime doesn't know. Without
// a namespace.
#ifndef CPP2RUST_LIBRARY_SYS_SELECT_H
#define CPP2RUST_LIBRARY_SYS_SELECT_H

#define pselect(count, in, out, except, time, set)                             \
  __system_pselect(count, in, out, except, time, set)
#include_next <sys/select.h>
#undef pselect

#ifdef __USE_XOPEN2K
#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// There is a set if has_set is 1.
int __cpp2rust_pselect(int count, fd_set *in, fd_set *out, fd_set *except,
                       const struct timespec *time, int has_set,
                       unsigned long set);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 29 "sys/select.h"
static inline int pselect(int count, fd_set *in, fd_set *out, fd_set *except,
                          const struct timespec *time, const __sigset_t *set) {
  return __cpp2rust_pselect(count, in, out, except, time, set != 0,
                            set ? set->__val[0] : 0);
}
#endif
#endif
