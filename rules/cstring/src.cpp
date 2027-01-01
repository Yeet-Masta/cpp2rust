// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <string.h>

const char *f6(const char *a0, int a1) { return strchr(a0, a1); }

const void *f12(const void *a0, int a1, size_t a2) {
  return memchr(a0, a1, a2);
}

const char *f13(const char *a0, int a1) { return strrchr(a0, a1); }

char *f14(char *a0, int a1) { return strrchr(a0, a1); }

const char *f19(const char *a0, const char *a1) { return strstr(a0, a1); }

char *f20(char *a0, const char *a1) { return strstr(a0, a1); }

const char *f22(const char *a0, const char *a1) { return strpbrk(a0, a1); }

char *f23(char *a0, const char *a1) { return strpbrk(a0, a1); }

#if defined(__linux__)
const void *f25(const void *a0, int a1, size_t a2) {
  return memrchr(a0, a1, a2);
}

void *f26(void *a0, int a1, size_t a2) { return memrchr(a0, a1, a2); }
#endif

const char *f52(const char *a0, const char *a1) { return strcasestr(a0, a1); }

char *f53(char *a0, const char *a1) { return strcasestr(a0, a1); }

const char *f54(const char *a0, int a1) { return strchrnul(a0, a1); }

char *f55(char *a0, int a1) { return strchrnul(a0, a1); }

char *f60(char *a0, int a1) { return strchr(a0, a1); }

void *f61(void *a0, int a1, size_t a2) { return memchr(a0, a1, a2); }

#if defined(__linux__)
const void *f62(const void *a0, int a1) { return rawmemchr(a0, a1); }

void *f63(void *a0, int a1) { return rawmemchr(a0, a1); }

const char *f64(const char *a0) { return basename(a0); }

char *f65(char *a0) { return basename(a0); }
#endif
