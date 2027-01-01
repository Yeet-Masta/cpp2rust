// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The mappings of characters by name. Without a namespace.
#ifndef CPP2RUST_LIBRARY_WCTYPE_H
#define CPP2RUST_LIBRARY_WCTYPE_H

#define wctrans(name) __system_wctrans(name)
#define towctrans(c, mapping) __system_towctrans(c, mapping)
#include_next <wctype.h>
#undef wctrans
#undef towctrans

#pragma GCC system_header
#ifdef __cplusplus
extern "C" {
#endif
extern int strcmp(const char *, const char *) __THROW __attribute_pure__;
#ifdef __cplusplus
}
#endif

// Not a system header, even if one includes it.
# 25 "wctype.h"
#ifdef __cplusplus
extern "C" {
#endif
static inline wctrans_t wctrans(const char *name) {
  if (strcmp(name, "tolower") == 0) {
    return (wctrans_t)1;
  }
  return (wctrans_t)(strcmp(name, "toupper") == 0 ? 2L : 0L);
}

static inline wint_t towctrans(wint_t c, wctrans_t mapping) {
  switch ((long)mapping) {
  case 1:
    return towlower(c);
  case 2:
    return towupper(c);
  default:
    return c;
  }
}
#ifdef __cplusplus
}
#endif
#endif
