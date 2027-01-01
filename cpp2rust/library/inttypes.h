// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The function that returns a structure, without a namespace.
#include_next <inttypes.h>

#if defined _INTTYPES_H && !defined CPP2RUST_LIBRARY_INTTYPES_H
#define CPP2RUST_LIBRARY_INTTYPES_H
#pragma GCC system_header

// Not a system header, even if one includes it.
# 13 "inttypes.h"
static inline imaxdiv_t __cpp2rust_imaxdiv(intmax_t a, intmax_t b) {
  imaxdiv_t result;
  result.quot = a / b;
  result.rem = a % b;
  return result;
}
#define imaxdiv(a, b) __cpp2rust_imaxdiv(a, b)
#endif
