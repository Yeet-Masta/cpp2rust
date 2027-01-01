// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VLVP2INTERSECTINTRIN_H
#define CPP2RUST_LIBRARY_AVX512VLVP2INTERSECTINTRIN_H

#define _mm256_2intersect_epi32 __clang_mm256_2intersect_epi32
#define _mm256_2intersect_epi64 __clang_mm256_2intersect_epi64
#define _mm_2intersect_epi32 __clang_mm_2intersect_epi32
#define _mm_2intersect_epi64 __clang_mm_2intersect_epi64

#include_next <avx512vlvp2intersectintrin.h>

#undef _mm256_2intersect_epi32
#undef _mm256_2intersect_epi64
#undef _mm_2intersect_epi32
#undef _mm_2intersect_epi64

#pragma GCC system_header

# 24 "avx512vlvp2intersectintrin.h"
static inline void _mm256_2intersect_epi32(__m256i a, __m256i b, __mmask8 *in_a,
                                           __mmask8 *in_b) {
  __v8si x = (__v8si)a, y = (__v8si)b;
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

static inline void _mm256_2intersect_epi64(__m256i a, __m256i b, __mmask8 *in_a,
                                           __mmask8 *in_b) {
  __v4di x = (__v4di)a, y = (__v4di)b;
  *in_a = 0;
  *in_b = 0;
  for (int i = 0; i < 4; ++i) {
    for (int j = 0; j < 4; ++j) {
      if (x[i] == y[j]) {
        *in_a |= 1 << i;
        *in_b |= 1 << j;
      }
    }
  }
}

static inline void _mm_2intersect_epi32(__m128i a, __m128i b, __mmask8 *in_a,
                                        __mmask8 *in_b) {
  __v4si x = (__v4si)a, y = (__v4si)b;
  *in_a = 0;
  *in_b = 0;
  for (int i = 0; i < 4; ++i) {
    for (int j = 0; j < 4; ++j) {
      if (x[i] == y[j]) {
        *in_a |= 1 << i;
        *in_b |= 1 << j;
      }
    }
  }
}

static inline void _mm_2intersect_epi64(__m128i a, __m128i b, __mmask8 *in_a,
                                        __mmask8 *in_b) {
  __v2di x = (__v2di)a, y = (__v2di)b;
  *in_a = 0;
  *in_b = 0;
  for (int i = 0; i < 2; ++i) {
    for (int j = 0; j < 2; ++j) {
      if (x[i] == y[j]) {
        *in_a |= 1 << i;
        *in_b |= 1 << j;
      }
    }
  }
}

#endif
