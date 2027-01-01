// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VP2INTERSECTINTRIN_H
#define CPP2RUST_LIBRARY_AVX512VP2INTERSECTINTRIN_H

#define _mm512_2intersect_epi32 __clang_mm512_2intersect_epi32
#define _mm512_2intersect_epi64 __clang_mm512_2intersect_epi64

#include_next <avx512vp2intersectintrin.h>

#undef _mm512_2intersect_epi32
#undef _mm512_2intersect_epi64

#pragma GCC system_header

# 20 "avx512vp2intersectintrin.h"
static inline void _mm512_2intersect_epi32(__m512i a, __m512i b,
                                           __mmask16 *in_a, __mmask16 *in_b) {
  __v16si x = (__v16si)a, y = (__v16si)b;
  *in_a = 0;
  *in_b = 0;
  for (int i = 0; i < 16; ++i) {
    for (int j = 0; j < 16; ++j) {
      if (x[i] == y[j]) {
        *in_a |= 1 << i;
        *in_b |= 1 << j;
      }
    }
  }
}

static inline void _mm512_2intersect_epi64(__m512i a, __m512i b, __mmask8 *in_a,
                                           __mmask8 *in_b) {
  __v8di x = (__v8di)a, y = (__v8di)b;
  *in_a = 0;
  *in_b = 0;
  for (int i = 0; i < 8; ++i) {
    for (int j = 0; j < 8; ++j) {
      if (x[i] == y[j]) {
        *in_a |= 1 << i;
        *in_b |= 1 << j;
      }
    }
  }
}

#endif
