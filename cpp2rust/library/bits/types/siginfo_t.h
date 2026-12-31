// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The members that a handler can read, without a namespace.
#ifndef __siginfo_t_defined
#define __siginfo_t_defined 1

#include <bits/types.h>

// Not a system header, even if one includes it.
# 12 "bits/types/siginfo_t.h"
#ifndef ____sigval_t_defined
#define ____sigval_t_defined
union sigval {
  int sival_int;
  void *sival_ptr;
};
typedef union sigval __sigval_t;
#endif

typedef struct {
  int si_signo;
  int si_errno;
  int si_code;
  __pid_t si_pid;
  __uid_t si_uid;
  int si_status;
  void *si_addr;
  __sigval_t si_value;
  long si_band;
  int si_fd;
  int si_timerid;
  int si_overrun;
  int __pad[17];
} siginfo_t;

#define si_int si_value.sival_int
#define si_ptr si_value.sival_ptr

#endif
