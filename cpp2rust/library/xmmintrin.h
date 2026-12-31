// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust. Those that take
// pointers, or that Rust lacks, are defined here.
#ifndef CPP2RUST_LIBRARY_XMMINTRIN_H
#define CPP2RUST_LIBRARY_XMMINTRIN_H

#define _mm_load_ps __clang_mm_load_ps
#define _mm_loadu_ps __clang_mm_loadu_ps
#define _mm_load_ss __clang_mm_load_ss
#define _mm_load1_ps __clang_mm_load1_ps
#define _mm_loadr_ps __clang_mm_loadr_ps
#define _mm_store_ss __clang_mm_store_ss
#define _mm_store_ps __clang_mm_store_ps
#define _mm_storeu_ps __clang_mm_storeu_ps
#define _mm_stream_ps __clang_mm_stream_ps
#define _mm_store1_ps __clang_mm_store1_ps
#define _mm_store_ps1 __clang_mm_store_ps1
#define _mm_storer_ps __clang_mm_storer_ps

#include_next <xmmintrin.h>

#undef _mm_load_ps
#undef _mm_loadu_ps
#undef _mm_load_ss
#undef _mm_load1_ps
#undef _mm_loadr_ps
#undef _mm_store_ss
#undef _mm_store_ps
#undef _mm_storeu_ps
#undef _mm_stream_ps
#undef _mm_store1_ps
#undef _mm_store_ps1
#undef _mm_storer_ps
#undef _mm_shuffle_ps
#undef _mm_cmp_ps
#undef _mm_cmp_ss

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m128 _mm_shuffle_ps(__m128 a, __m128 b, int c);
__m128 _mm_cmp_ps(__m128 a, __m128 b, int c);
__m128 _mm_cmp_ss(__m128 a, __m128 b, int c);
#ifdef __cplusplus
}
#endif

# 54 "xmmintrin.h"
static inline __m128 _mm_load_ps(const float *p) {
  __m128 result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m128 _mm_loadu_ps(const float *p) {
  __m128 result;
  __builtin_memcpy(&result, p, sizeof result);
  return result;
}

static inline __m128 _mm_load_ss(const float *p) { return _mm_set_ss(*p); }

static inline __m128 _mm_load1_ps(const float *p) { return _mm_set1_ps(*p); }

static inline __m128 _mm_loadr_ps(const float *p) {
  return _mm_set_ps(p[0], p[1], p[2], p[3]);
}

static inline void _mm_store_ss(float *p, __m128 value) { *p = value[0]; }

static inline void _mm_store_ps(float *p, __m128 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_storeu_ps(float *p, __m128 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_stream_ps(void *p, __m128 value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_store1_ps(float *p, __m128 value) {
  p[0] = p[1] = p[2] = p[3] = value[0];
}

static inline void _mm_store_ps1(float *p, __m128 value) {
  p[0] = p[1] = p[2] = p[3] = value[0];
}

static inline void _mm_storer_ps(float *p, __m128 value) {
  for (int i = 0; i < 4; ++i) {
    p[i] = value[3 - i];
  }
}

#endif
