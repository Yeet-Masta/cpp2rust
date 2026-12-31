// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iconv.h>

iconv_t f1(const char *a0, const char *a1) { return iconv_open(a0, a1); }

size_t f2(iconv_t a0, char **a1, size_t *a2, char **a3, size_t *a4) {
  return iconv(a0, a1, a2, a3, a4);
}

int f3(iconv_t a0) { return iconv_close(a0); }
