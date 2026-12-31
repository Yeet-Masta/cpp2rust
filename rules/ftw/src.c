// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <ftw.h>

typedef struct FTW t1;

int f1(const char *a0, int (*a1)(const char *, const struct stat *, int),
       int a2) {
  return ftw(a0, a1, a2);
}

int f2(const char *a0,
       int (*a1)(const char *, const struct stat *, int, struct FTW *), int a2,
       int a3) {
  return nftw(a0, a1, a2, a3);
}
