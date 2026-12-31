// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <glob.h>

typedef glob_t t1;

int f1(const char *a0, int a1, int (*a2)(const char *, int), glob_t *a3) {
  return glob(a0, a1, a2, a3);
}

void f2(glob_t *a0) { return globfree(a0); }
