// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#undef _GNU_SOURCE
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <wchar.h>

size_t f1(const wchar_t *a0) { return (wcslen)(a0); }

wchar_t *f2(wchar_t *a0, const wchar_t *a1) { return (wcscpy)(a0, a1); }

wchar_t *f3(wchar_t *a0, const wchar_t *a1, size_t a2) {
  return (wcsncpy)(a0, a1, a2);
}

wchar_t *f4(wchar_t *a0, const wchar_t *a1) { return (wcscat)(a0, a1); }

int f5(const wchar_t *a0, const wchar_t *a1) { return (wcscmp)(a0, a1); }

int f6(const wchar_t *a0, const wchar_t *a1, size_t a2) {
  return (wcsncmp)(a0, a1, a2);
}

#if !defined(__cplusplus) || defined(__GLIBCXX__)
wchar_t *f7(const wchar_t *a0, wchar_t a1) { return (wcschr)(a0, a1); }
#endif

#if !defined(__cplusplus) || defined(__GLIBCXX__)
wchar_t *f8(const wchar_t *a0, wchar_t a1) { return (wcsrchr)(a0, a1); }
#endif

#if !defined(__cplusplus) || defined(__GLIBCXX__)
wchar_t *f9(const wchar_t *a0, const wchar_t *a1) { return (wcsstr)(a0, a1); }
#endif

wchar_t *f10(wchar_t *a0, const wchar_t *a1, size_t a2) {
  return (wmemcpy)(a0, a1, a2);
}

wchar_t *f11(wchar_t *a0, const wchar_t *a1, size_t a2) {
  return (wmemmove)(a0, a1, a2);
}

wchar_t *f12(wchar_t *a0, wchar_t a1, size_t a2) {
  return (wmemset)(a0, a1, a2);
}

int f13(const wchar_t *a0, const wchar_t *a1, size_t a2) {
  return (wmemcmp)(a0, a1, a2);
}

#if !defined(__cplusplus) || defined(__GLIBCXX__)
wchar_t *f14(const wchar_t *a0, wchar_t a1, size_t a2) {
  return (wmemchr)(a0, a1, a2);
}
#endif

long f15(const wchar_t *a0, wchar_t **a1, int a2) {
  return (wcstol)(a0, a1, a2);
}

double f16(const wchar_t *a0, wchar_t **a1) { return (wcstod)(a0, a1); }

size_t f25(wchar_t *a0, const char *a1, size_t a2) {
  return (mbstowcs)(a0, a1, a2);
}

size_t f26(char *a0, const wchar_t *a1, size_t a2) {
  return (wcstombs)(a0, a1, a2);
}

int f27(wchar_t *a0, const char *a1, size_t a2) { return (mbtowc)(a0, a1, a2); }

int f28(char *a0, wchar_t a1) { return (wctomb)(a0, a1); }

int f29(const char *a0, size_t a1) { return (mblen)(a0, a1); }

wint_t f30(int a0) { return (btowc)(a0); }

int f31(wint_t a0) { return (wctob)(a0); }

unsigned long f32(const wchar_t *a0, wchar_t **a1, int a2) {
  return (wcstoul)(a0, a1, a2);
}

long long f33(const wchar_t *a0, wchar_t **a1, int a2) {
  return (wcstoll)(a0, a1, a2);
}

unsigned long long f34(const wchar_t *a0, wchar_t **a1, int a2) {
  return (wcstoull)(a0, a1, a2);
}

float f35(const wchar_t *a0, wchar_t **a1) { return (wcstof)(a0, a1); }

size_t f36(const wchar_t *a0, const wchar_t *a1) { return (wcsspn)(a0, a1); }

size_t f37(const wchar_t *a0, const wchar_t *a1) { return (wcscspn)(a0, a1); }

wchar_t *f38(const wchar_t *a0) { return (wcsdup)(a0); }

wint_t f39(wchar_t a0, FILE *a1) { return (fputwc)(a0, a1); }

wint_t f40(wchar_t a0, FILE *a1) { return (putwc)(a0, a1); }

wint_t f41(wchar_t a0) { return (putwchar)(a0); }

int f42(const wchar_t *a0, FILE *a1) { return (fputws)(a0, a1); }

int (*f43)(const wchar_t *, ...) = wprintf;

int (*f44)(FILE *, const wchar_t *, ...) = fwprintf;

int (*f45)(wchar_t *, size_t, const wchar_t *, ...) = swprintf;

#if !defined(__cplusplus) || defined(__GLIBCXX__)
wchar_t *f46(const wchar_t *a0, const wchar_t *a1) { return (wcspbrk)(a0, a1); }
#endif

int f49(unsigned a0, int a1) { return __cpp2rust_decode(a0, a1); }

long f50(wchar_t a0) { return __cpp2rust_encode(a0); }

int f51(wchar_t a0) { return __cpp2rust_wcwidth(a0); }

wint_t f52(FILE *a0) { return (fgetwc)(a0); }

wint_t f53(wint_t a0, FILE *a1) { return (ungetwc)(a0, a1); }

FILE *f54(wchar_t **a0, size_t *a1) { return open_wmemstream(a0, a1); }
