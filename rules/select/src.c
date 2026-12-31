// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <sys/select.h>

typedef fd_set t1;

int f1(int nfds, fd_set *readfds, fd_set *writefds, fd_set *exceptfds,
       struct timeval *timeout) {
  return select(nfds, readfds, writefds, exceptfds, timeout);
}

void f2(int fd, fd_set *set) { return FD_SET(fd, set); }
void f3(int fd, fd_set *set) { return FD_CLR(fd, set); }
int f4(int fd, const fd_set *set) { return FD_ISSET(fd, set); }
void f5(fd_set *set) { return FD_ZERO(set); }

int f6(int a0, fd_set *a1, fd_set *a2, fd_set *a3, const struct timespec *a4,
       int a5, unsigned long a6) {
  return __cpp2rust_pselect(a0, a1, a2, a3, a4, a5, a6);
}
