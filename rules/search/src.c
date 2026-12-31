// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <search.h>
#include <stdlib.h>

void f1(void *a0, size_t a1, size_t a2,
        int (*a3)(const void *, const void *, void *), void *a4) {
  return qsort_r(a0, a1, a2, a3, a4);
}

void *f2(const void *a0, const void *a1, size_t *a2, size_t a3,
         int (*a4)(const void *, const void *)) {
  return lfind(a0, a1, a2, a3, a4);
}

void *f3(const void *a0, void *a1, size_t *a2, size_t a3,
         int (*a4)(const void *, const void *)) {
  return lsearch(a0, a1, a2, a3, a4);
}
