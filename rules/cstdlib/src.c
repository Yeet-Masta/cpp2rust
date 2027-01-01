// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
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

int f21(int a0) { return abs(a0); }

long f22(long a0) { return labs(a0); }

long long f23(long long a0) { return llabs(a0); }

double f24(const char *a0) { return atof(a0); }

double f25(const char *a0, char **a1) { return strtold(a0, a1); }

int f26(void) { return rand(); }

void f27(unsigned a0) { return srand(a0); }

long f28(void) { return random(); }

void f29(unsigned a0) { return srandom(a0); }

double f30(void) { return drand48(); }

long f31(void) { return lrand48(); }

long f32(void) { return mrand48(); }

void f33(long a0) { return srand48(a0); }

int f34(unsigned *a0) { return rand_r(a0); }

void *f35(size_t a0, size_t a1) { return aligned_alloc(a0, a1); }

int f36(void **a0, size_t a1, size_t a2) { return posix_memalign(a0, a1, a2); }

int f37(const char *a0, const char *a1, int a2) { return setenv(a0, a1, a2); }

int f38(const char *a0) { return unsetenv(a0); }

int f39(const char *a0) { return system(a0); }

int f40(char *a0) { return mkstemp(a0); }

int f41(void (*a0)(void)) { return atexit(a0); }

typedef div_t t1;

typedef ldiv_t t2;

typedef lldiv_t t3;

div_t f42(int a0, int a1) { return div(a0, a1); }

ldiv_t f43(long a0, long a1) { return ldiv(a0, a1); }

lldiv_t f44(long long a0, long long a1) { return lldiv(a0, a1); }

void *f45(void *a0, size_t a1, size_t a2) { return reallocarray(a0, a1, a2); }

char *f46(const char *a0) { return secure_getenv(a0); }

char *f47(char *a0) { return mkdtemp(a0); }

char *f48(double a0, int a1, int *a2, int *a3) { return ecvt(a0, a1, a2, a3); }

char *f49(double a0, int a1, int *a2, int *a3) { return fcvt(a0, a1, a2, a3); }

char *f50(double a0, int a1, char *a2) { return gcvt(a0, a1, a2); }

int f51(char *a0) { return putenv(a0); }

int f52(char **a0, char *const *a1, char **a2) { return getsubopt(a0, a1, a2); }

void f53(int a0) { return quick_exit(a0); }

int f54(void (*a0)(void)) { return at_quick_exit(a0); }

char *f55(unsigned a0, char *a1, size_t a2) { return initstate(a0, a1, a2); }

char *f56(char *a0) { return setstate(a0); }

#ifdef __linux__
int f57(void (*a0)(int, void *), void *a1) { return on_exit(a0, a1); }
#endif

#ifdef __linux__
long long f58(const char *a0, char **a1, int a2) { return strtoq(a0, a1, a2); }

unsigned long long f59(const char *a0, char **a1, int a2) {
  return strtouq(a0, a1, a2);
}
#endif

unsigned short *f60(unsigned short *a0) { return seed48(a0); }

#ifdef __linux__
#include <malloc.h>

void *f61(size_t a0, size_t a1) { return memalign(a0, a1); }

void *f62(size_t a0) { return valloc(a0); }

void *f63(size_t a0) { return pvalloc(a0); }

size_t f64(void *a0) { return malloc_usable_size(a0); }
#endif
