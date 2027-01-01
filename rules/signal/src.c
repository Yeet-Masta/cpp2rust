// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <signal.h>

typedef sig_t t1;

// sighandler_t is an extension.
void (*f1(int a0, void (*a1)(int)))(int) { return signal(a0, a1); }

int f2(int a0) { return raise(a0); }

int f3(int a0, int a1) { return kill(a0, a1); }

void (*f4(int a0, int a1, void (*a2)(int), int *a3, unsigned long *a4,
          int *a5))(int) {
  return __cpp2rust_sigaction(a0, a1, a2, a3, a4, a5);
}

void f5(void (*a0)(int, int, int, int, unsigned, int, long, int,
                   unsigned long)) {
  return __cpp2rust_set_siginfo_handler(a0);
}

unsigned long f6(int a0, unsigned long a1, int *a2) {
  return __cpp2rust_sigprocmask(a0, a1, a2);
}

unsigned long f7(void) { return __cpp2rust_sigpending(); }

int f8(unsigned long a0) { return __cpp2rust_sigsuspend(a0); }

int f9(unsigned long a0, int *a1) { return __cpp2rust_sigwait(a0, a1); }

int f10(int a0, int a1) { return killpg(a0, a1); }

int f11(unsigned long a0, long a1, long a2, long *a3) {
  return __cpp2rust_sigtimedwait(a0, a1, a2, a3);
}

int f12(int a0, int a1, unsigned long a2) {
  return __cpp2rust_sigqueue(a0, a1, a2);
}

void f13(void) { return __builtin_debugtrap(); }

int f14(int a0, void *a1, int a2, unsigned long a3, void **a4, int *a5,
        unsigned long *a6) {
  return __cpp2rust_sigaltstack(a0, a1, a2, a3, a4, a5, a6);
}

void f15(const char *a0, int a1, int a2, long a3, unsigned a4, int a5) {
  return __cpp2rust_psiginfo(a0, a1, a2, a3, a4, a5);
}
