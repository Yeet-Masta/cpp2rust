// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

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

#ifndef __cplusplus
wchar_t *f7(const wchar_t *a0, wchar_t a1) { return (wcschr)(a0, a1); }
#endif

#ifndef __cplusplus
wchar_t *f8(const wchar_t *a0, wchar_t a1) { return (wcsrchr)(a0, a1); }
#endif

#ifndef __cplusplus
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

#ifndef __cplusplus
wchar_t *f14(const wchar_t *a0, wchar_t a1, size_t a2) {
  return (wmemchr)(a0, a1, a2);
}
#endif

long f15(const wchar_t *a0, wchar_t **a1, int a2) {
  return (wcstol)(a0, a1, a2);
}

double f16(const wchar_t *a0, wchar_t **a1) { return (wcstod)(a0, a1); }
