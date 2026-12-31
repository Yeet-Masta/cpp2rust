// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_PMMINTRIN_H
#define CPP2RUST_LIBRARY_PMMINTRIN_H

#define _mm_lddqu_si128 __clang_mm_lddqu_si128

#include_next <pmmintrin.h>

#undef _mm_lddqu_si128

#pragma GCC system_header

# 17 "pmmintrin.h"
static inline __m128i _mm_lddqu_si128(const __m128i_u *p) {
  __m128i result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

#endif
