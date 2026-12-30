// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <stdlib.h>

void f1(void) { return abort(); }

void f2(void *a0) { return free(a0); }

void *f3(size_t a0) { return malloc(a0); }

void *f4(void *a0, size_t a1) { return realloc(a0, a1); }

void *f5(size_t nmemb, size_t size) { return calloc(nmemb, size); }

char *f6(const char *name) { return getenv(name); }

void *f7(const void *key, const void *base, size_t nmemb, size_t size,
         int (*compar)(const void *, const void *)) {
  return bsearch(key, base, nmemb, size, compar);
}

void f8(void *base, size_t nmemb, size_t size,
        int (*compar)(const void *, const void *)) {
  return qsort(base, nmemb, size, compar);
}

char *f9(const char *path, char *resolved_path) {
  return realpath(path, resolved_path);
}

void f10(int a0) { return exit(a0); }

int f11(const char *a0) { return atoi(a0); }

long f12(const char *a0) { return atol(a0); }

long long f13(const char *a0) { return atoll(a0); }

long f14(const char *a0, char **a1, int a2) { return strtol(a0, a1, a2); }

unsigned long f15(const char *a0, char **a1, int a2) {
  return strtoul(a0, a1, a2);
}

long long f16(const char *a0, char **a1, int a2) { return strtoll(a0, a1, a2); }

unsigned long long f17(const char *a0, char **a1, int a2) {
  return strtoull(a0, a1, a2);
}

double f18(const char *a0, char **a1) { return strtod(a0, a1); }

float f19(const char *a0, char **a1) { return strtof(a0, a1); }

void f20(int a0) { return _Exit(a0); }
