// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The variadic function, without a namespace.
#ifndef CPP2RUST_LIBRARY_ULIMIT_H
#define CPP2RUST_LIBRARY_ULIMIT_H

#define ulimit __system_ulimit
#include_next <ulimit.h>
#undef ulimit
#include <errno.h>
#include <stdarg.h>
#include <sys/resource.h>
#include <unistd.h>

#pragma GCC system_header

// Not a system header, even if one includes it.
# 20 "ulimit.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline long __cpp2rust_blocks(rlim_t size) {
  return size == RLIM_INFINITY ? 0x7fffffffffffffffL : (long)(size / 512);
}

static inline long ulimit(int command, ...) {
  struct rlimit limit;
  if (command == UL_GETFSIZE) {
    return getrlimit(RLIMIT_FSIZE, &limit) != 0
               ? -1
               : __cpp2rust_blocks(limit.rlim_cur);
  }
  if (command == __UL_GETOPENMAX) {
    return sysconf(_SC_OPEN_MAX);
  }
  if (command != UL_SETFSIZE) {
    errno = EINVAL;
    return -1;
  }
  va_list args;
  va_start(args, command);
  long blocks = va_arg(args, long);
  va_end(args);
  limit.rlim_cur = (rlim_t)blocks > RLIM_INFINITY / 512 ? RLIM_INFINITY
                                                        : (rlim_t)blocks * 512;
  limit.rlim_max = limit.rlim_cur;
  return setrlimit(RLIMIT_FSIZE, &limit) != 0 ? -1 : blocks;
}
#ifdef __cplusplus
}
#endif
#endif
