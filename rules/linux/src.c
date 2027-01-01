// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#ifdef __linux__
#include <dlfcn.h>
#include <execinfo.h>
#include <malloc.h>
#include <sys/epoll.h>
#include <sys/ipc.h>
#include <sys/mount.h>
#include <sys/prctl.h>
#include <sys/sem.h>
#include <unistd.h>
#include <utmpx.h>

int (*f1)(int, ...) = prctl;

int (*f2)(int, int, int, ...) = semctl;

int f3(const char *a0, const char *a1, const char *a2, unsigned long a3,
       const void *a4) {
  return mount(a0, a1, a2, a3, a4);
}

void f4(unsigned long *a0) { return __cpp2rust_mallinfo(a0); }

int f5(int a0, const void *a1, void *a2) { return __cpp2rust_utmp(a0, a1, a2); }

long (*f6)(long, ...) = syscall;

int f7(int a0, void *a1, int a2, long a3, int a4, unsigned long a5) {
  return __cpp2rust_epoll_pwait(a0, a1, a2, a3, a4, a5);
}

int f8(void **a0, int a1) { return backtrace(a0, a1); }

char **f9(void *const *a0, int a1) { return backtrace_symbols(a0, a1); }

void f10(void *const *a0, int a1, int a2) {
  return backtrace_symbols_fd(a0, a1, a2);
}

void *f11(const char *a0, int a1) { return dlopen(a0, a1); }

void *f12(void *a0, const char *a1) { return dlsym(a0, a1); }

int f13(void *a0) { return dlclose(a0); }

char *f14(void) { return dlerror(); }

void *f15(void *a0, const char *a1, const char *a2) {
  return dlvsym(a0, a1, a2);
}
#endif
