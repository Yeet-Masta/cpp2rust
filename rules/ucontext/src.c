// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <ucontext.h>

#ifdef __linux__
unsigned long f1(void *a0) { return __cpp2rust_save_context(a0); }

unsigned long f2(void *a0, unsigned long (*a1)(void *), void *a2) {
  return __cpp2rust_make_context(a0, a1, a2);
}

int f3(void *a0, const void *a1, unsigned long *a2, unsigned long a3) {
  return __cpp2rust_switch_context(a0, a1, a2, a3);
}
#endif
