// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <inttypes.h>

intmax_t f1(const char *a0, char **a1, int a2) { return strtoimax(a0, a1, a2); }

uintmax_t f2(const char *a0, char **a1, int a2) {
  return strtoumax(a0, a1, a2);
}

intmax_t f3(intmax_t a0) { return imaxabs(a0); }
