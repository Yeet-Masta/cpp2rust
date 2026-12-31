// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <getopt.h>
#include <unistd.h>

typedef struct option t1;

int f1(int a0, char *const *a1, const char *a2) { return getopt(a0, a1, a2); }

int f2(int a0, char *const *a1, const char *a2, const struct option *a3,
       int *a4) {
  return getopt_long(a0, a1, a2, a3, a4);
}

int f3(int a0, char *const *a1, const char *a2, const struct option *a3,
       int *a4) {
  return getopt_long_only(a0, a1, a2, a3, a4);
}

char **f4(void) { return cpp2rust_optarg(); }

int *f5(void) { return cpp2rust_optind(); }

int *f6(void) { return cpp2rust_opterr(); }

int *f7(void) { return cpp2rust_optopt(); }
