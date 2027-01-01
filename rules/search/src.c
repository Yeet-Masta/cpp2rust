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

typedef ENTRY t1;

void *f4(const void *a0, void **a1, int (*a2)(const void *, const void *)) {
  return tsearch(a0, a1, a2);
}

void *f5(const void *a0, void *const *a1,
         int (*a2)(const void *, const void *)) {
  return tfind(a0, a1, a2);
}

void *f6(const void *a0, void **a1, int (*a2)(const void *, const void *)) {
  return tdelete(a0, a1, a2);
}

void f7(const void *a0, void (*a1)(const void *, VISIT, int)) {
  return twalk(a0, a1);
}

void f8(void *a0, void (*a1)(void *)) { return tdestroy(a0, a1); }

int f9(size_t a0) { return hcreate(a0); }

void f10(void) { return hdestroy(); }

ENTRY *f11(ENTRY a0, ACTION a1) { return hsearch(a0, a1); }

void f12(void *a0, void *a1) { return insque(a0, a1); }

void f13(void *a0) { return remque(a0); }

void f14(const void *a0, void (*a1)(const void *, VISIT, void *), void *a2) {
  return twalk_r(a0, a1, a2);
}
