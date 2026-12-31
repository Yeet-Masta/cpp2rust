// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// waitid takes a siginfo_t, whose translation the runtime doesn't know. Without
// a namespace.
#ifndef CPP2RUST_LIBRARY_SYS_WAIT_H
#define CPP2RUST_LIBRARY_SYS_WAIT_H

#define waitid(type, id, info, options) __system_waitid(type, id, info, options)
#include_next <sys/wait.h>
#undef waitid

#if defined __USE_XOPEN_EXTENDED || defined __USE_XOPEN2K8
#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
// The fields are the signal, code, process, user and status.
int __cpp2rust_waitid(int type, unsigned id, int *fields, int options);
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 26 "sys/wait.h"
static inline int waitid(idtype_t type, __id_t id, siginfo_t *info,
                         int options) {
  int fields[5] = {0};
  int result = __cpp2rust_waitid(type, id, fields, options);
  if (result == 0 && info) {
    info->si_signo = fields[0];
    info->si_errno = 0;
    info->si_code = fields[1];
    info->si_pid = fields[2];
    info->si_uid = (__uid_t)fields[3];
    info->si_status = fields[4];
  }
  return result;
}
#endif
#endif
