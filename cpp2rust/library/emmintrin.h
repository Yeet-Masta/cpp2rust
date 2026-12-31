// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust. Those that take
// pointers, or that Rust lacks, are defined here.
#ifndef CPP2RUST_LIBRARY_EMMINTRIN_H
#define CPP2RUST_LIBRARY_EMMINTRIN_H

#define _mm_load_pd __clang_mm_load_pd
#define _mm_loadu_pd __clang_mm_loadu_pd
#define _mm_load1_pd __clang_mm_load1_pd
#define _mm_loadr_pd __clang_mm_loadr_pd
#define _mm_load_sd __clang_mm_load_sd
#define _mm_loadh_pd __clang_mm_loadh_pd
#define _mm_loadl_pd __clang_mm_loadl_pd
#define _mm_store_sd __clang_mm_store_sd
#define _mm_storel_pd __clang_mm_storel_pd
#define _mm_storeh_pd __clang_mm_storeh_pd
#define _mm_store_pd __clang_mm_store_pd
#define _mm_storeu_pd __clang_mm_storeu_pd
#define _mm_store1_pd __clang_mm_store1_pd
#define _mm_store_pd1 __clang_mm_store_pd1
#define _mm_storer_pd __clang_mm_storer_pd
#define _mm_load_si128 __clang_mm_load_si128
#define _mm_loadu_si128 __clang_mm_loadu_si128
#define _mm_loadu_si64 __clang_mm_loadu_si64
#define _mm_storeu_si64 __clang_mm_storeu_si64
#define _mm_loadu_si32 __clang_mm_loadu_si32
#define _mm_storeu_si32 __clang_mm_storeu_si32
#define _mm_loadu_si16 __clang_mm_loadu_si16
#define _mm_storeu_si16 __clang_mm_storeu_si16
#define _mm_loadl_epi64 __clang_mm_loadl_epi64
#define _mm_storel_epi64 __clang_mm_storel_epi64
#define _mm_store_si128 __clang_mm_store_si128
#define _mm_storeu_si128 __clang_mm_storeu_si128
#define _mm_stream_pd __clang_mm_stream_pd
#define _mm_stream_si128 __clang_mm_stream_si128
#define _mm_stream_si32 __clang_mm_stream_si32
#define _mm_stream_si64 __clang_mm_stream_si64
#define _mm_maskmoveu_si128 __clang_mm_maskmoveu_si128

#include_next <emmintrin.h>

#undef _mm_load_pd
#undef _mm_loadu_pd
#undef _mm_load1_pd
#undef _mm_loadr_pd
#undef _mm_load_sd
#undef _mm_loadh_pd
#undef _mm_loadl_pd
#undef _mm_store_sd
#undef _mm_storel_pd
#undef _mm_storeh_pd
#undef _mm_store_pd
#undef _mm_storeu_pd
#undef _mm_store1_pd
#undef _mm_store_pd1
#undef _mm_storer_pd
#undef _mm_load_si128
#undef _mm_loadu_si128
#undef _mm_loadu_si64
#undef _mm_storeu_si64
#undef _mm_loadu_si32
#undef _mm_storeu_si32
#undef _mm_loadu_si16
#undef _mm_storeu_si16
#undef _mm_loadl_epi64
#undef _mm_storel_epi64
#undef _mm_store_si128
#undef _mm_storeu_si128
#undef _mm_stream_pd
#undef _mm_stream_si128
#undef _mm_stream_si32
#undef _mm_stream_si64
#undef _mm_maskmoveu_si128
#undef _mm_slli_si128
#undef _mm_bslli_si128
#undef _mm_srli_si128
#undef _mm_bsrli_si128
#undef _mm_extract_epi16
#undef _mm_insert_epi16
#undef _mm_shuffle_epi32
#undef _mm_shufflelo_epi16
#undef _mm_shufflehi_epi16
#undef _mm_shuffle_pd
#undef _mm_cmp_pd
#undef _mm_cmp_sd
// A builtin function of clang.
#define _mm_clflush(p) ((void)(p))

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m128i _mm_slli_si128(__m128i a, int b);
__m128i _mm_bslli_si128(__m128i a, int b);
__m128i _mm_srli_si128(__m128i a, int b);
__m128i _mm_bsrli_si128(__m128i a, int b);
int _mm_extract_epi16(__m128i a, int b);
__m128i _mm_insert_epi16(__m128i a, int b, int c);
__m128i _mm_shuffle_epi32(__m128i a, int b);
__m128i _mm_shufflelo_epi16(__m128i a, int b);
__m128i _mm_shufflehi_epi16(__m128i a, int b);
__m128d _mm_shuffle_pd(__m128d a, __m128d b, int c);
__m128d _mm_cmp_pd(__m128d a, __m128d b, int c);
__m128d _mm_cmp_sd(__m128d a, __m128d b, int c);
#ifdef __cplusplus
}
#endif

# 114 "emmintrin.h"
static inline __m128d _mm_load_pd(const double *p) {
  __m128d result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m128d _mm_loadu_pd(const double *p) {
  __m128d result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m128d _mm_load1_pd(const double *p) { return _mm_set1_pd(*p); }

static inline __m128d _mm_loadr_pd(const double *p) {
  return _mm_set_pd(p[0], p[1]);
}

static inline __m128d _mm_load_sd(const double *p) { return _mm_set_sd(*p); }

static inline __m128d _mm_loadh_pd(__m128d a, const double *p) {
  a[1] = *p;
  return a;
}

static inline __m128d _mm_loadl_pd(__m128d a, const double *p) {
  a[0] = *p;
  return a;
}

static inline void _mm_store_sd(double *p, __m128d value) { *p = value[0]; }

static inline void _mm_storel_pd(double *p, __m128d value) { *p = value[0]; }

static inline void _mm_storeh_pd(double *p, __m128d value) { *p = value[1]; }

static inline void _mm_store_pd(double *p, __m128d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_storeu_pd(double *p, __m128d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_store1_pd(double *p, __m128d value) {
  p[0] = p[1] = value[0];
}

static inline void _mm_store_pd1(double *p, __m128d value) {
  p[0] = p[1] = value[0];
}

static inline void _mm_storer_pd(double *p, __m128d value) {
  p[0] = value[1];
  p[1] = value[0];
}

static inline __m128i _mm_load_si128(const __m128i *p) {
  __m128i result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m128i _mm_loadu_si128(const __m128i_u *p) {
  __m128i result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m128i _mm_loadu_si64(const void *p) {
  long long value;
  __builtin_memcpy(&value, p, sizeof value);
  return _mm_set_epi64x(0, (unsigned long long)value);
}

static inline void _mm_storeu_si64(void *p, __m128i value) {
  __builtin_memcpy(p, &value, 8);
}

static inline __m128i _mm_loadu_si32(const void *p) {
  int value;
  __builtin_memcpy(&value, p, sizeof value);
  return _mm_set_epi64x(0, (unsigned int)value);
}

static inline void _mm_storeu_si32(void *p, __m128i value) {
  __builtin_memcpy(p, &value, 4);
}

static inline __m128i _mm_loadu_si16(const void *p) {
  short value;
  __builtin_memcpy(&value, p, sizeof value);
  return _mm_set_epi64x(0, (unsigned short)value);
}

static inline void _mm_storeu_si16(void *p, __m128i value) {
  __builtin_memcpy(p, &value, 2);
}

static inline __m128i _mm_loadl_epi64(const __m128i_u *p) {
  return _mm_loadu_si64(p);
}

static inline void _mm_storel_epi64(__m128i_u *p, __m128i value) {
  __builtin_memcpy(p, &value, 8);
}

static inline void _mm_store_si128(__m128i *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_storeu_si128(__m128i_u *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_stream_pd(void *p, __m128d value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_stream_si128(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_stream_si32(void *p, int value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_stream_si64(void *p, long long value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_maskmoveu_si128(__m128i value, __m128i mask, char *p) {
  __v16qi bytes = (__v16qi)value, used = (__v16qi)mask;
  for (int i = 0; i < 16; ++i) {
    if (used[i] < 0) {
      p[i] = bytes[i];
    }
  }
}

#endif
