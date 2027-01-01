// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VLVBMI2INTRIN_H
#define CPP2RUST_LIBRARY_AVX512VLVBMI2INTRIN_H

#define _mm_mask_compressstoreu_epi16 __clang_mm_mask_compressstoreu_epi16
#define _mm_mask_compressstoreu_epi8 __clang_mm_mask_compressstoreu_epi8
#define _mm_mask_expandloadu_epi16 __clang_mm_mask_expandloadu_epi16
#define _mm_maskz_expandloadu_epi16 __clang_mm_maskz_expandloadu_epi16
#define _mm_mask_expandloadu_epi8 __clang_mm_mask_expandloadu_epi8
#define _mm_maskz_expandloadu_epi8 __clang_mm_maskz_expandloadu_epi8
#define _mm256_mask_compressstoreu_epi16 __clang_mm256_mask_compressstoreu_epi16
#define _mm256_mask_compressstoreu_epi8 __clang_mm256_mask_compressstoreu_epi8
#define _mm256_mask_expandloadu_epi16 __clang_mm256_mask_expandloadu_epi16
#define _mm256_maskz_expandloadu_epi16 __clang_mm256_maskz_expandloadu_epi16
#define _mm256_mask_expandloadu_epi8 __clang_mm256_mask_expandloadu_epi8
#define _mm256_maskz_expandloadu_epi8 __clang_mm256_maskz_expandloadu_epi8

#include_next <avx512vlvbmi2intrin.h>

#undef _mm_mask_compressstoreu_epi16
#undef _mm_mask_compressstoreu_epi8
#undef _mm_mask_expandloadu_epi16
#undef _mm_maskz_expandloadu_epi16
#undef _mm_mask_expandloadu_epi8
#undef _mm_maskz_expandloadu_epi8
#undef _mm256_mask_compressstoreu_epi16
#undef _mm256_mask_compressstoreu_epi8
#undef _mm256_mask_expandloadu_epi16
#undef _mm256_maskz_expandloadu_epi16
#undef _mm256_mask_expandloadu_epi8
#undef _mm256_maskz_expandloadu_epi8
#undef _mm256_shldi_epi64
#undef _mm256_mask_shldi_epi64
#undef _mm256_maskz_shldi_epi64
#undef _mm_shldi_epi64
#undef _mm_mask_shldi_epi64
#undef _mm_maskz_shldi_epi64
#undef _mm256_shldi_epi32
#undef _mm256_mask_shldi_epi32
#undef _mm256_maskz_shldi_epi32
#undef _mm_shldi_epi32
#undef _mm_mask_shldi_epi32
#undef _mm_maskz_shldi_epi32
#undef _mm256_shldi_epi16
#undef _mm256_mask_shldi_epi16
#undef _mm256_maskz_shldi_epi16
#undef _mm_shldi_epi16
#undef _mm_mask_shldi_epi16
#undef _mm_maskz_shldi_epi16
#undef _mm256_shrdi_epi64
#undef _mm256_mask_shrdi_epi64
#undef _mm256_maskz_shrdi_epi64
#undef _mm_shrdi_epi64
#undef _mm_mask_shrdi_epi64
#undef _mm_maskz_shrdi_epi64
#undef _mm256_shrdi_epi32
#undef _mm256_mask_shrdi_epi32
#undef _mm256_maskz_shrdi_epi32
#undef _mm_shrdi_epi32
#undef _mm_mask_shrdi_epi32
#undef _mm_maskz_shrdi_epi32
#undef _mm256_shrdi_epi16
#undef _mm256_mask_shrdi_epi16
#undef _mm256_maskz_shrdi_epi16
#undef _mm_shrdi_epi16
#undef _mm_mask_shrdi_epi16
#undef _mm_maskz_shrdi_epi16

#pragma GCC system_header

__m256i _mm256_shldi_epi64(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shldi_epi64(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_shldi_epi64(__mmask8 a, __m256i b, __m256i c, int d);
__m128i _mm_shldi_epi64(__m128i a, __m128i b, int c);
__m128i _mm_mask_shldi_epi64(__m128i a, __mmask8 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_shldi_epi64(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_shldi_epi32(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shldi_epi32(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_shldi_epi32(__mmask8 a, __m256i b, __m256i c, int d);
__m128i _mm_shldi_epi32(__m128i a, __m128i b, int c);
__m128i _mm_mask_shldi_epi32(__m128i a, __mmask8 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_shldi_epi32(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_shldi_epi16(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shldi_epi16(__m256i a, __mmask16 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_shldi_epi16(__mmask16 a, __m256i b, __m256i c, int d);
__m128i _mm_shldi_epi16(__m128i a, __m128i b, int c);
__m128i _mm_mask_shldi_epi16(__m128i a, __mmask8 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_shldi_epi16(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_shrdi_epi64(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shrdi_epi64(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_shrdi_epi64(__mmask8 a, __m256i b, __m256i c, int d);
__m128i _mm_shrdi_epi64(__m128i a, __m128i b, int c);
__m128i _mm_mask_shrdi_epi64(__m128i a, __mmask8 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_shrdi_epi64(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_shrdi_epi32(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shrdi_epi32(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_shrdi_epi32(__mmask8 a, __m256i b, __m256i c, int d);
__m128i _mm_shrdi_epi32(__m128i a, __m128i b, int c);
__m128i _mm_mask_shrdi_epi32(__m128i a, __mmask8 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_shrdi_epi32(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_shrdi_epi16(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shrdi_epi16(__m256i a, __mmask16 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_shrdi_epi16(__mmask16 a, __m256i b, __m256i c, int d);
__m128i _mm_shrdi_epi16(__m128i a, __m128i b, int c);
__m128i _mm_mask_shrdi_epi16(__m128i a, __mmask8 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_shrdi_epi16(__mmask8 a, __m128i b, __m128i c, int d);

# 125 "avx512vlvbmi2intrin.h"
static inline void _mm_mask_compressstoreu_epi16(void *p, __mmask8 mask,
                                                 __m128i value) {
  __v8hi lanes = (__v8hi)value;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_compressstoreu_epi8(void *p, __mmask16 mask,
                                                __m128i value) {
  __v16qi lanes = (__v16qi)value;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m128i _mm_mask_expandloadu_epi16(__m128i other, __mmask8 mask,
                                                 const void *p) {
  __v8hi result = (__v8hi)other;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m128i _mm_mask_expandloadu_epi8(__m128i other, __mmask16 mask,
                                                const void *p) {
  __v16qi result = (__v16qi)other;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline void _mm256_mask_compressstoreu_epi16(void *p, __mmask16 mask,
                                                    __m256i value) {
  __v16hi lanes = (__v16hi)value;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_compressstoreu_epi8(void *p, __mmask32 mask,
                                                   __m256i value) {
  __v32qi lanes = (__v32qi)value;
  int next = 0;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m256i
_mm256_mask_expandloadu_epi16(__m256i other, __mmask16 mask, const void *p) {
  __v16hi result = (__v16hi)other;
  int next = 0;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m256i
_mm256_mask_expandloadu_epi8(__m256i other, __mmask32 mask, const void *p) {
  __v32qi result = (__v32qi)other;
  int next = 0;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m128i _mm_maskz_expandloadu_epi16(__mmask8 mask,
                                                  const void *p) {
  return _mm_mask_expandloadu_epi16(_mm_setzero_si128(), mask, p);
}

static inline __m128i _mm_maskz_expandloadu_epi8(__mmask16 mask,
                                                 const void *p) {
  return _mm_mask_expandloadu_epi8(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_expandloadu_epi16(__mmask16 mask,
                                                     const void *p) {
  return _mm256_mask_expandloadu_epi16(_mm256_setzero_si256(), mask, p);
}

static inline __m256i _mm256_maskz_expandloadu_epi8(__mmask32 mask,
                                                    const void *p) {
  return _mm256_mask_expandloadu_epi8(_mm256_setzero_si256(), mask, p);
}

#endif
