// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <poll.h>

typedef struct pollfd t1;
typedef nfds_t t2;

int f1(struct pollfd *fds, nfds_t nfds, int timeout) {
  return poll(fds, nfds, timeout);
}

#ifdef __linux__
int f2(struct pollfd *fds, nfds_t nfds, const struct timespec *time,
       int has_set, unsigned long set) {
  return __cpp2rust_ppoll(fds, nfds, time, has_set, set);
}
#endif
