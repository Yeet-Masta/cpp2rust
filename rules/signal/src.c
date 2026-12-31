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
