// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <wchar.h>

const wchar_t *f17(const wchar_t *a0, wchar_t a1) { return wcschr(a0, a1); }

wchar_t *f18(wchar_t *a0, wchar_t a1) { return wcschr(a0, a1); }

const wchar_t *f19(const wchar_t *a0, wchar_t a1) { return wcsrchr(a0, a1); }

wchar_t *f20(wchar_t *a0, wchar_t a1) { return wcsrchr(a0, a1); }

const wchar_t *f21(const wchar_t *a0, const wchar_t *a1) {
  return wcsstr(a0, a1);
}

wchar_t *f22(wchar_t *a0, const wchar_t *a1) { return wcsstr(a0, a1); }

const wchar_t *f23(const wchar_t *a0, wchar_t a1, size_t a2) {
  return wmemchr(a0, a1, a2);
}

wchar_t *f24(wchar_t *a0, wchar_t a1, size_t a2) { return wmemchr(a0, a1, a2); }
