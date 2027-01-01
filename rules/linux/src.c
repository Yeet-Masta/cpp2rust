// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#ifdef __linux__
#include <malloc.h>
#include <sys/ipc.h>
#include <sys/mount.h>
#include <sys/prctl.h>
#include <sys/sem.h>
#include <utmpx.h>

int (*f1)(int, ...) = prctl;

int (*f2)(int, int, int, ...) = semctl;

int f3(const char *a0, const char *a1, const char *a2, unsigned long a3,
       const void *a4) {
  return mount(a0, a1, a2, a3, a4);
}

void f4(unsigned long *a0) { return __cpp2rust_mallinfo(a0); }

int f5(int a0, const void *a1, void *a2) { return __cpp2rust_utmp(a0, a1, a2); }
#endif
