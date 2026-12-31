// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust. Those that take
// pointers, or that Rust lacks, are defined here.
#ifndef CPP2RUST_LIBRARY_SMMINTRIN_H
#define CPP2RUST_LIBRARY_SMMINTRIN_H

#define _mm_stream_load_si128 __clang_mm_stream_load_si128

#include_next <smmintrin.h>

#undef _mm_stream_load_si128
#undef _mm_round_ps
#undef _mm_round_ss
#undef _mm_round_pd
#undef _mm_round_sd
#undef _mm_blend_pd
#undef _mm_blend_ps
#undef _mm_blend_epi16
#undef _mm_dp_ps
#undef _mm_dp_pd
#undef _mm_insert_ps
#undef _mm_extract_ps
#undef _mm_insert_epi8
#undef _mm_insert_epi32
#undef _mm_insert_epi64
#undef _mm_extract_epi8
#undef _mm_extract_epi32
#undef _mm_extract_epi64
#undef _mm_mpsadbw_epu8
#undef _mm_cmpistrm
#undef _mm_cmpistri
#undef _mm_cmpestrm
#undef _mm_cmpestri
#undef _mm_cmpistra
#undef _mm_cmpistrc
#undef _mm_cmpistro
#undef _mm_cmpistrs
#undef _mm_cmpistrz
#undef _mm_cmpestra
#undef _mm_cmpestrc
#undef _mm_cmpestro
#undef _mm_cmpestrs
#undef _mm_cmpestrz

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m128 _mm_round_ps(__m128 a, int b);
__m128 _mm_round_ss(__m128 a, __m128 b, int c);
__m128d _mm_round_pd(__m128d a, int b);
__m128d _mm_round_sd(__m128d a, __m128d b, int c);
__m128d _mm_blend_pd(__m128d a, __m128d b, int c);
__m128 _mm_blend_ps(__m128 a, __m128 b, int c);
__m128i _mm_blend_epi16(__m128i a, __m128i b, int c);
__m128 _mm_dp_ps(__m128 a, __m128 b, int c);
__m128d _mm_dp_pd(__m128d a, __m128d b, int c);
void _mm_insert_ps(int a, int b, int c);
int _mm_extract_ps(__m128 a, int b);
__m128i _mm_insert_epi8(__m128i a, int b, int c);
__m128i _mm_insert_epi32(__m128i a, int b, int c);
__m128i _mm_insert_epi64(__m128i a, long long b, int c);
int _mm_extract_epi8(__m128i a, int b);
int _mm_extract_epi32(__m128i a, int b);
long long _mm_extract_epi64(__m128i a, int b);
__m128i _mm_mpsadbw_epu8(__m128i a, __m128i b, int c);
__m128i _mm_cmpistrm(__m128i a, __m128i b, int c);
int _mm_cmpistri(__m128i a, __m128i b, int c);
__m128i _mm_cmpestrm(__m128i a, int b, __m128i c, int d, int e);
int _mm_cmpestri(__m128i a, int b, __m128i c, int d, int e);
int _mm_cmpistra(__m128i a, __m128i b, int c);
int _mm_cmpistrc(__m128i a, __m128i b, int c);
int _mm_cmpistro(__m128i a, __m128i b, int c);
int _mm_cmpistrs(__m128i a, __m128i b, int c);
int _mm_cmpistrz(__m128i a, __m128i b, int c);
int _mm_cmpestra(__m128i a, int b, __m128i c, int d, int e);
int _mm_cmpestrc(__m128i a, int b, __m128i c, int d, int e);
int _mm_cmpestro(__m128i a, int b, __m128i c, int d, int e);
int _mm_cmpestrs(__m128i a, int b, __m128i c, int d, int e);
int _mm_cmpestrz(__m128i a, int b, __m128i c, int d, int e);
#ifdef __cplusplus
}
#endif

# 90 "smmintrin.h"
static inline __m128i _mm_stream_load_si128(const void *p) {
  return _mm_load_si128((const __m128i *)p);
}

#endif
