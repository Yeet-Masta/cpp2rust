// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512BWINTRIN_H
#define CPP2RUST_LIBRARY_AVX512BWINTRIN_H

#define _kortest_mask32_u8 __clang_kortest_mask32_u8
#define _kortest_mask64_u8 __clang_kortest_mask64_u8
#define _ktest_mask32_u8 __clang_ktest_mask32_u8
#define _ktest_mask64_u8 __clang_ktest_mask64_u8
#define _load_mask32 __clang_load_mask32
#define _load_mask64 __clang_load_mask64
#define _store_mask32 __clang_store_mask32
#define _store_mask64 __clang_store_mask64
#define _mm512_mask_cvtepi16_storeu_epi8 __clang_mm512_mask_cvtepi16_storeu_epi8
#define _mm512_mask_cvtsepi16_storeu_epi8                                      \
  __clang_mm512_mask_cvtsepi16_storeu_epi8
#define _mm512_mask_cvtusepi16_storeu_epi8                                     \
  __clang_mm512_mask_cvtusepi16_storeu_epi8
#define _mm512_loadu_epi16 __clang_mm512_loadu_epi16
#define _mm512_mask_loadu_epi16 __clang_mm512_mask_loadu_epi16
#define _mm512_maskz_loadu_epi16 __clang_mm512_maskz_loadu_epi16
#define _mm512_loadu_epi8 __clang_mm512_loadu_epi8
#define _mm512_mask_loadu_epi8 __clang_mm512_mask_loadu_epi8
#define _mm512_maskz_loadu_epi8 __clang_mm512_maskz_loadu_epi8
#define _mm512_storeu_epi16 __clang_mm512_storeu_epi16
#define _mm512_mask_storeu_epi16 __clang_mm512_mask_storeu_epi16
#define _mm512_storeu_epi8 __clang_mm512_storeu_epi8
#define _mm512_mask_storeu_epi8 __clang_mm512_mask_storeu_epi8

#include_next <avx512bwintrin.h>

#undef _kortest_mask32_u8
#undef _kortest_mask64_u8
#undef _ktest_mask32_u8
#undef _ktest_mask64_u8
#undef _load_mask32
#undef _load_mask64
#undef _store_mask32
#undef _store_mask64
#undef _mm512_mask_cvtepi16_storeu_epi8
#undef _mm512_mask_cvtsepi16_storeu_epi8
#undef _mm512_mask_cvtusepi16_storeu_epi8
#undef _mm512_loadu_epi16
#undef _mm512_mask_loadu_epi16
#undef _mm512_maskz_loadu_epi16
#undef _mm512_loadu_epi8
#undef _mm512_mask_loadu_epi8
#undef _mm512_maskz_loadu_epi8
#undef _mm512_storeu_epi16
#undef _mm512_mask_storeu_epi16
#undef _mm512_storeu_epi8
#undef _mm512_mask_storeu_epi8
#undef _kshiftli_mask32
#undef _kshiftri_mask32
#undef _kshiftli_mask64
#undef _kshiftri_mask64
#undef _mm512_cmp_epi8_mask
#undef _mm512_mask_cmp_epi8_mask
#undef _mm512_cmp_epu8_mask
#undef _mm512_mask_cmp_epu8_mask
#undef _mm512_cmp_epi16_mask
#undef _mm512_mask_cmp_epi16_mask
#undef _mm512_cmp_epu16_mask
#undef _mm512_mask_cmp_epu16_mask
#undef _mm512_cmpeq_epi8_mask
#undef _mm512_mask_cmpeq_epi8_mask
#undef _mm512_cmpge_epi8_mask
#undef _mm512_mask_cmpge_epi8_mask
#undef _mm512_cmpgt_epi8_mask
#undef _mm512_mask_cmpgt_epi8_mask
#undef _mm512_cmple_epi8_mask
#undef _mm512_mask_cmple_epi8_mask
#undef _mm512_cmplt_epi8_mask
#undef _mm512_mask_cmplt_epi8_mask
#undef _mm512_cmpneq_epi8_mask
#undef _mm512_mask_cmpneq_epi8_mask
#undef _mm512_cmpeq_epu8_mask
#undef _mm512_mask_cmpeq_epu8_mask
#undef _mm512_cmpge_epu8_mask
#undef _mm512_mask_cmpge_epu8_mask
#undef _mm512_cmpgt_epu8_mask
#undef _mm512_mask_cmpgt_epu8_mask
#undef _mm512_cmple_epu8_mask
#undef _mm512_mask_cmple_epu8_mask
#undef _mm512_cmplt_epu8_mask
#undef _mm512_mask_cmplt_epu8_mask
#undef _mm512_cmpneq_epu8_mask
#undef _mm512_mask_cmpneq_epu8_mask
#undef _mm512_cmpeq_epi16_mask
#undef _mm512_mask_cmpeq_epi16_mask
#undef _mm512_cmpge_epi16_mask
#undef _mm512_mask_cmpge_epi16_mask
#undef _mm512_cmpgt_epi16_mask
#undef _mm512_mask_cmpgt_epi16_mask
#undef _mm512_cmple_epi16_mask
#undef _mm512_mask_cmple_epi16_mask
#undef _mm512_cmplt_epi16_mask
#undef _mm512_mask_cmplt_epi16_mask
#undef _mm512_cmpneq_epi16_mask
#undef _mm512_mask_cmpneq_epi16_mask
#undef _mm512_cmpeq_epu16_mask
#undef _mm512_mask_cmpeq_epu16_mask
#undef _mm512_cmpge_epu16_mask
#undef _mm512_mask_cmpge_epu16_mask
#undef _mm512_cmpgt_epu16_mask
#undef _mm512_mask_cmpgt_epu16_mask
#undef _mm512_cmple_epu16_mask
#undef _mm512_mask_cmple_epu16_mask
#undef _mm512_cmplt_epu16_mask
#undef _mm512_mask_cmplt_epu16_mask
#undef _mm512_cmpneq_epu16_mask
#undef _mm512_mask_cmpneq_epu16_mask
#undef _mm512_shufflehi_epi16
#undef _mm512_mask_shufflehi_epi16
#undef _mm512_maskz_shufflehi_epi16
#undef _mm512_shufflelo_epi16
#undef _mm512_mask_shufflelo_epi16
#undef _mm512_maskz_shufflelo_epi16
#undef _mm512_bslli_epi128
#undef _mm512_bsrli_epi128
#undef _mm512_alignr_epi8
#undef _mm512_mask_alignr_epi8
#undef _mm512_maskz_alignr_epi8
#undef _mm512_dbsad_epu8
#undef _mm512_mask_dbsad_epu8
#undef _mm512_maskz_dbsad_epu8

#pragma GCC system_header

__mmask32 _kshiftli_mask32(__mmask32 a, unsigned int b);
__mmask32 _kshiftri_mask32(__mmask32 a, unsigned int b);
__mmask64 _kshiftli_mask64(__mmask64 a, unsigned int b);
__mmask64 _kshiftri_mask64(__mmask64 a, unsigned int b);
__mmask64 _mm512_cmp_epi8_mask(__m512i a, __m512i b, int c);
__mmask64 _mm512_mask_cmp_epi8_mask(__mmask64 a, __m512i b, __m512i c, int d);
__mmask64 _mm512_cmp_epu8_mask(__m512i a, __m512i b, int c);
__mmask64 _mm512_mask_cmp_epu8_mask(__mmask64 a, __m512i b, __m512i c, int d);
__mmask32 _mm512_cmp_epi16_mask(__m512i a, __m512i b, int c);
__mmask32 _mm512_mask_cmp_epi16_mask(__mmask32 a, __m512i b, __m512i c, int d);
__mmask32 _mm512_cmp_epu16_mask(__m512i a, __m512i b, int c);
__mmask32 _mm512_mask_cmp_epu16_mask(__mmask32 a, __m512i b, __m512i c, int d);
__mmask64 _mm512_cmpeq_epi8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpeq_epi8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpge_epi8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpge_epi8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpgt_epi8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpgt_epi8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmple_epi8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmple_epi8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmplt_epi8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmplt_epi8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpneq_epi8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpneq_epi8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpeq_epu8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpeq_epu8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpge_epu8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpge_epu8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpgt_epu8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpgt_epu8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmple_epu8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmple_epu8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmplt_epu8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmplt_epu8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask64 _mm512_cmpneq_epu8_mask(__m512i a, __m512i b);
__mmask64 _mm512_mask_cmpneq_epu8_mask(__mmask64 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpeq_epi16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpeq_epi16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpge_epi16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpge_epi16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpgt_epi16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpgt_epi16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmple_epi16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmple_epi16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmplt_epi16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmplt_epi16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpneq_epi16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpneq_epi16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpeq_epu16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpeq_epu16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpge_epu16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpge_epu16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpgt_epu16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpgt_epu16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmple_epu16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmple_epu16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmplt_epu16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmplt_epu16_mask(__mmask32 a, __m512i b, __m512i c);
__mmask32 _mm512_cmpneq_epu16_mask(__m512i a, __m512i b);
__mmask32 _mm512_mask_cmpneq_epu16_mask(__mmask32 a, __m512i b, __m512i c);
__m512i _mm512_shufflehi_epi16(__m512i a, int b);
__m512i _mm512_mask_shufflehi_epi16(__m512i a, __mmask32 b, __m512i c, int d);
__m512i _mm512_maskz_shufflehi_epi16(__mmask32 a, __m512i b, int c);
__m512i _mm512_shufflelo_epi16(__m512i a, int b);
__m512i _mm512_mask_shufflelo_epi16(__m512i a, __mmask32 b, __m512i c, int d);
__m512i _mm512_maskz_shufflelo_epi16(__mmask32 a, __m512i b, int c);
__m512i _mm512_bslli_epi128(__m512i a, int b);
__m512i _mm512_bsrli_epi128(__m512i a, int b);
__m512i _mm512_alignr_epi8(__m512i a, __m512i b, int c);
__m512i _mm512_mask_alignr_epi8(__m512i a, __mmask64 b, __m512i c, __m512i d,
                                int e);
__m512i _mm512_maskz_alignr_epi8(__mmask64 a, __m512i b, __m512i c, int d);
__m512i _mm512_dbsad_epu8(__m512i a, __m512i b, int c);
__m512i _mm512_mask_dbsad_epu8(__m512i a, __mmask32 b, __m512i c, __m512i d,
                               int e);
__m512i _mm512_maskz_dbsad_epu8(__mmask32 a, __m512i b, __m512i c, int d);

# 211 "avx512bwintrin.h"
static inline unsigned char _kortest_mask32_u8(__mmask32 a, __mmask32 b,
                                               unsigned char *ones) {
  __mmask32 any = a | b;
  *ones = any == (__mmask32)-1;
  return any == 0;
}

static inline unsigned char _kortest_mask64_u8(__mmask64 a, __mmask64 b,
                                               unsigned char *ones) {
  __mmask64 any = a | b;
  *ones = any == (__mmask64)-1;
  return any == 0;
}

static inline unsigned char _ktest_mask32_u8(__mmask32 a, __mmask32 b,
                                             unsigned char *and_not) {
  *and_not = (__mmask32)(~a & b) == 0;
  return (__mmask32)(a & b) == 0;
}

static inline unsigned char _ktest_mask64_u8(__mmask64 a, __mmask64 b,
                                             unsigned char *and_not) {
  *and_not = (__mmask64)(~a & b) == 0;
  return (__mmask64)(a & b) == 0;
}

static inline __mmask32 _load_mask32(__mmask32 *p) { return *p; }

static inline __mmask64 _load_mask64(__mmask64 *p) { return *p; }

static inline void _store_mask32(__mmask32 *p, __mmask32 mask) { *p = mask; }

static inline void _store_mask64(__mmask64 *p, __mmask64 mask) { *p = mask; }

static inline void _mm512_mask_cvtepi16_storeu_epi8(void *p, __mmask32 mask,
                                                    __m512i value) {
  __v32qi lanes = (__v32qi)_mm512_cvtepi16_epi8(value);
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtsepi16_storeu_epi8(void *p, __mmask32 mask,
                                                     __m512i value) {
  __v32qi lanes = (__v32qi)_mm512_cvtsepi16_epi8(value);
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_mask_cvtusepi16_storeu_epi8(void *p, __mmask32 mask,
                                                      __m512i value) {
  __v32qi lanes = (__v32qi)_mm512_cvtusepi16_epi8(value);
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m512i _mm512_loadu_epi16(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_mask_loadu_epi16(__m512i other, __mmask32 mask,
                                              const void *p) {
  __v32hi result = (__v32hi)other;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      short lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline __m512i _mm512_loadu_epi8(const void *p) {
  __m512i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m512i _mm512_mask_loadu_epi8(__m512i other, __mmask64 mask,
                                             const void *p) {
  __v64qi result = (__v64qi)other;
  for (int i = 0; i < 64; ++i) {
    if (mask >> i & 1) {
      char lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m512i)result;
}

static inline void _mm512_storeu_epi16(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_storeu_epi16(void *p, __mmask32 mask,
                                            __m512i value) {
  __v32hi lanes = (__v32hi)value;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm512_storeu_epi8(void *p, __m512i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm512_mask_storeu_epi8(void *p, __mmask64 mask,
                                           __m512i value) {
  __v64qi lanes = (__v64qi)value;
  for (int i = 0; i < 64; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m512i _mm512_maskz_loadu_epi16(__mmask32 mask, const void *p) {
  return _mm512_mask_loadu_epi16(_mm512_setzero_si512(), mask, p);
}

static inline __m512i _mm512_maskz_loadu_epi8(__mmask64 mask, const void *p) {
  return _mm512_mask_loadu_epi8(_mm512_setzero_si512(), mask, p);
}

#endif
