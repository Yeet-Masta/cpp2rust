// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <langinfo.h>
#include <locale.h>
#include <monetary.h>
#include <stdlib.h>
#include <time.h>
#include <wchar.h>

typedef struct __locale_struct t1;

char *f1(int category, const char *locale) {
  return setlocale(category, locale);
}

char *f2(nl_item item) { return nl_langinfo(item); }

char *f3(int a0) { return __cpp2rust_locale_string(a0); }

char f4(int a0) { return __cpp2rust_locale_number(a0); }

locale_t f5(int a0, const char *a1, locale_t a2) {
  return newlocale(a0, a1, a2);
}

locale_t f6(locale_t a0) { return duplocale(a0); }

void f7(locale_t a0) { return freelocale(a0); }

locale_t f8(locale_t a0) { return uselocale(a0); }

long f9(const char *a0, char **a1, int a2, locale_t a3) {
  return strtol_l(a0, a1, a2, a3);
}

unsigned long f10(const char *a0, char **a1, int a2, locale_t a3) {
  return strtoul_l(a0, a1, a2, a3);
}

long long f11(const char *a0, char **a1, int a2, locale_t a3) {
  return strtoll_l(a0, a1, a2, a3);
}

unsigned long long f12(const char *a0, char **a1, int a2, locale_t a3) {
  return strtoull_l(a0, a1, a2, a3);
}

double f13(const char *a0, char **a1, locale_t a2) {
  return strtod_l(a0, a1, a2);
}

float f14(const char *a0, char **a1, locale_t a2) {
  return strtof_l(a0, a1, a2);
}

long double f15(const char *a0, char **a1, locale_t a2) {
  return strtold_l(a0, a1, a2);
}

size_t f16(char *a0, size_t a1, const char *a2, const struct tm *a3,
           locale_t a4) {
  return strftime_l(a0, a1, a2, a3, a4);
}

ssize_t (*f17)(char *, size_t, const char *, ...) = strfmon;

ssize_t (*f18)(char *, size_t, locale_t, const char *, ...) = strfmon_l;
