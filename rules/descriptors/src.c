// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <fcntl.h>
#include <stdlib.h>
#include <unistd.h>

int f1(const char *a0, mode_t a1) { return creat(a0, a1); }

int (*f2)(int, const char *, int, ...) = openat;

int f3(int *a0, int a1) { return pipe2(a0, a1); }

int f4(int a0, int a1, int a2) { return dup3(a0, a1, a2); }

int f5(int a0) { return posix_openpt(a0); }

#ifdef __linux__
#include <sys/epoll.h>
#include <sys/inotify.h>
#include <sys/mman.h>
#include <sys/timerfd.h>

int f6(int a0) { return epoll_create(a0); }

int f7(int a0) { return epoll_create1(a0); }

int f8(int a0, int a1) { return timerfd_create(a0, a1); }

int f9(void) { return inotify_init(); }

int f10(int a0) { return inotify_init1(a0); }

int f11(const char *a0, unsigned a1) { return memfd_create(a0, a1); }

#include <sys/signalfd.h>

int f12(int a0, unsigned long a1, int a2) {
  return __cpp2rust_signalfd(a0, a1, a2);
}
#endif
