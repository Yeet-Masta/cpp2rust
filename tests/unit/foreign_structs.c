// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of C whose structs have no rule.

#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/resource.h>
#include <sys/statvfs.h>
#include <sys/sysinfo.h>
#include <sys/time.h>
#include <sys/timerfd.h>
#include <unistd.h>
static double seconds(struct timeval t) { return t.tv_sec + t.tv_usec / 1e6; }
static struct rusage usage(void) {
  struct rusage u;
  memset(&u, 0, sizeof u);
  if (getrusage(RUSAGE_SELF, &u))
    perror("getrusage");
  return u;
}
int main(void) {
  struct rusage u = usage();
  printf("%d %d %zu\n", u.ru_maxrss > 0, seconds(u.ru_utime) >= 0, sizeof u);
  struct rusage *h = malloc(sizeof *h);
  *h = u;
  h->ru_maxrss = 5;
  printf("%ld %d\n", h->ru_maxrss, u.ru_maxrss != 5);
  free(h);
  struct rlimit l = {0, 0};
  printf("%d %d\n", getrlimit(RLIMIT_NOFILE, &l), l.rlim_cur > 0);
  struct itimerval t = {{0, 0}, {100, 0}}, old;
  printf("%d\n", setitimer(ITIMER_REAL, &t, NULL));
  printf("%d %d\n", getitimer(ITIMER_REAL, &old), old.it_value.tv_sec > 90);
  memset(&t, 0, sizeof t);
  setitimer(ITIMER_REAL, &t, &old);
  printf("%d\n", old.it_value.tv_sec > 90);
  struct sysinfo si;
  printf("%d %d\n", sysinfo(&si), si.uptime > 0);
  struct statvfs sv;
  printf("%d %d\n", statvfs("/", &sv), sv.f_bsize > 0);
  int fd = timerfd_create(CLOCK_MONOTONIC, 0);
  struct itimerspec it = {{0, 0}, {0, 1000}};
  printf("%d\n", timerfd_settime(fd, 0, &it, NULL));
  uint64_t n = 0;
  printf("%zd %d\n", read(fd, &n, 8), (int)n);
  int ep = epoll_create1(0);
  struct epoll_event ev = {.events = EPOLLIN, .data.fd = 42};
  int p[2];
  if (pipe(p))
    return 1;
  printf("%d\n", epoll_ctl(ep, EPOLL_CTL_ADD, p[0], &ev));
  if (write(p[1], "x", 1) != 1)
    return 1;
  struct epoll_event got[4];
  int k = epoll_wait(ep, got, 4, 1000);
  printf("%d %d %d\n", k, got[0].data.fd, got[0].events == EPOLLIN);
  printf("%d\n", epoll_ctl(ep, EPOLL_CTL_DEL, p[0], NULL));
  printf("%d %d\n", epoll_ctl(ep, EPOLL_CTL_DEL, p[0], NULL), errno == ENOENT);
  close(fd);
  close(ep);
  close(p[0]);
  close(p[1]);
  return 0;
}
