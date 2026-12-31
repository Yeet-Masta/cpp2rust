// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// signalfd takes a sigset_t, whose translation the runtime doesn't know.
// Without a namespace.
#ifndef CPP2RUST_LIBRARY_SYS_SIGNALFD_H
#define CPP2RUST_LIBRARY_SYS_SIGNALFD_H

#define signalfd(fd, set, flags) __system_signalfd(fd, set, flags)
#include_next <sys/signalfd.h>
#undef signalfd

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
int __cpp2rust_signalfd(int fd, unsigned long set, int flags);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 24 "sys/signalfd.h"
static inline int signalfd(int fd, const __sigset_t *set, int flags) {
  return __cpp2rust_signalfd(fd, set->__val[0], flags);
}
#endif
