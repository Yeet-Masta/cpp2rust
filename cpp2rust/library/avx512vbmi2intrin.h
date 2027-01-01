// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VBMI2INTRIN_H
#define CPP2RUST_LIBRARY_AVX512VBMI2INTRIN_H

#define _mm512_mask_compressstoreu_epi16 __clang_mm512_mask_compressstoreu_epi16
#define _mm512_mask_compressstoreu_epi8 __clang_mm512_mask_compressstoreu_epi8
#define _mm512_mask_expandloadu_epi16 __clang_mm512_mask_expandloadu_epi16
#define _mm512_maskz_expandloadu_epi16 __clang_mm512_maskz_expandloadu_epi16
#define _mm512_mask_expandloadu_epi8 __clang_mm512_mask_expandloadu_epi8
#define _mm512_maskz_expandloadu_epi8 __clang_mm512_maskz_expandloadu_epi8

#include_next <avx512vbmi2intrin.h>

#undef _mm512_mask_compressstoreu_epi16
#undef _mm512_mask_compressstoreu_epi8
#undef _mm512_mask_expandloadu_epi16
#undef _mm512_maskz_expandloadu_epi16
#undef _mm512_mask_expandloadu_epi8
#undef _mm512_maskz_expandloadu_epi8
#undef _mm512_shldi_epi64
#undef _mm512_mask_shldi_epi64
#undef _mm512_maskz_shldi_epi64
#undef _mm512_shldi_epi32
#undef _mm512_mask_shldi_epi32
#undef _mm512_maskz_shldi_epi32
#undef _mm512_shldi_epi16
#undef _mm512_mask_shldi_epi16
#undef _mm512_maskz_shldi_epi16
#undef _mm512_shrdi_epi64
#undef _mm512_mask_shrdi_epi64
#undef _mm512_maskz_shrdi_epi64
#undef _mm512_shrdi_epi32
#undef _mm512_mask_shrdi_epi32
#undef _mm512_maskz_shrdi_epi32
#undef _mm512_shrdi_epi16
#undef _mm512_mask_shrdi_epi16
#undef _mm512_maskz_shrdi_epi16

#pragma GCC system_header

__m512i _mm512_shldi_epi64(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shldi_epi64(__m512i a, __mmask8 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_shldi_epi64(__mmask8 a, __m512i b, __m512i c, int d);
__m512i _mm512_shldi_epi32(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shldi_epi32(__m512i a, __mmask16 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_shldi_epi32(__mmask16 a, __m512i b, __m512i c, int d);
__m512i _mm512_shldi_epi16(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shldi_epi16(__m512i a, __mmask32 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_shldi_epi16(__mmask32 a, __m512i b, __m512i c, int d);
__m512i _mm512_shrdi_epi64(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shrdi_epi64(__m512i a, __mmask8 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_shrdi_epi64(__mmask8 a, __m512i b, __m512i c, int d);
__m512i _mm512_shrdi_epi32(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shrdi_epi32(__m512i a, __mmask16 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_shrdi_epi32(__mmask16 a, __m512i b, __m512i c, int d);
__m512i _mm512_shrdi_epi16(__m512i a, __m512i b, int c);
__m512i _mm512_mask_shrdi_epi16(__m512i a, __mmask32 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_shrdi_epi16(__mmask32 a, __m512i b, __m512i c, int d);

# 71 "avx512vbmi2intrin.h"
static inline void _mm512_mask_compressstoreu_epi16(void *p, __mmask32 mask,
                                                    __m512i value) {
  __v32hi lanes = (__v32hi)value;
  int next = 0;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_compressstoreu_epi8(void *p, __mmask64 mask,
                                                   __m512i value) {
  __v64qi lanes = (__v64qi)value;
  int next = 0;
  for (int i = 0; i < 64; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m512i
_mm512_mask_expandloadu_epi16(__m512i other, __mmask32 mask, const void *p) {
  __v32hi result = (__v32hi)other;
  int next = 0;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      short lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline __m512i
_mm512_mask_expandloadu_epi8(__m512i other, __mmask64 mask, const void *p) {
  __v64qi result = (__v64qi)other;
  int next = 0;
  for (int i = 0; i < 64; ++i) {
    if (mask >> i & 1) {
      char lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline __m512i _mm512_maskz_expandloadu_epi16(__mmask32 mask,
                                                     const void *p) {
  return _mm512_mask_expandloadu_epi16(_mm512_setzero_si512(), mask, p);
}

static inline __m512i _mm512_maskz_expandloadu_epi8(__mmask64 mask,
                                                    const void *p) {
  return _mm512_mask_expandloadu_epi8(_mm512_setzero_si512(), mask, p);
}

#endif
