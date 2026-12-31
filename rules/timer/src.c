// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <time.h>

#ifdef __linux__
long f1(int a0, int a1, int a2, unsigned long a3, int a4) {
  return __cpp2rust_timer_create(a0, a1, a2, a3, a4);
}

long f2(int a0, void (*a1)(void *), void *a2) {
  return __cpp2rust_timer_create_thread(a0, a1, a2);
}

int f3(long a0) { return __cpp2rust_timer_delete(a0); }

int f4(long a0, int a1, const long *a2, long *a3) {
  return __cpp2rust_timer_settime(a0, a1, a2, a3);
}

int f5(long a0, long *a1) { return __cpp2rust_timer_gettime(a0, a1); }

int f6(long a0) { return __cpp2rust_timer_getoverrun(a0); }
#endif
