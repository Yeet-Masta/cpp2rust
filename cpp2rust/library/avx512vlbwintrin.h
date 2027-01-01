// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VLBWINTRIN_H
#define CPP2RUST_LIBRARY_AVX512VLBWINTRIN_H

#define _mm_mask_cvtepi16_storeu_epi8 __clang_mm_mask_cvtepi16_storeu_epi8
#define _mm_mask_cvtsepi16_storeu_epi8 __clang_mm_mask_cvtsepi16_storeu_epi8
#define _mm_mask_cvtusepi16_storeu_epi8 __clang_mm_mask_cvtusepi16_storeu_epi8
#define _mm256_mask_cvtepi16_storeu_epi8 __clang_mm256_mask_cvtepi16_storeu_epi8
#define _mm256_mask_cvtsepi16_storeu_epi8                                      \
  __clang_mm256_mask_cvtsepi16_storeu_epi8
#define _mm256_mask_cvtusepi16_storeu_epi8                                     \
  __clang_mm256_mask_cvtusepi16_storeu_epi8
#define _mm_loadu_epi16 __clang_mm_loadu_epi16
#define _mm_mask_loadu_epi16 __clang_mm_mask_loadu_epi16
#define _mm_maskz_loadu_epi16 __clang_mm_maskz_loadu_epi16
#define _mm256_loadu_epi16 __clang_mm256_loadu_epi16
#define _mm256_mask_loadu_epi16 __clang_mm256_mask_loadu_epi16
#define _mm256_maskz_loadu_epi16 __clang_mm256_maskz_loadu_epi16
#define _mm_loadu_epi8 __clang_mm_loadu_epi8
#define _mm_mask_loadu_epi8 __clang_mm_mask_loadu_epi8
#define _mm_maskz_loadu_epi8 __clang_mm_maskz_loadu_epi8
#define _mm256_loadu_epi8 __clang_mm256_loadu_epi8
#define _mm256_mask_loadu_epi8 __clang_mm256_mask_loadu_epi8
#define _mm256_maskz_loadu_epi8 __clang_mm256_maskz_loadu_epi8
#define _mm_storeu_epi16 __clang_mm_storeu_epi16
#define _mm_mask_storeu_epi16 __clang_mm_mask_storeu_epi16
#define _mm256_storeu_epi16 __clang_mm256_storeu_epi16
#define _mm256_mask_storeu_epi16 __clang_mm256_mask_storeu_epi16
#define _mm_storeu_epi8 __clang_mm_storeu_epi8
#define _mm_mask_storeu_epi8 __clang_mm_mask_storeu_epi8
#define _mm256_storeu_epi8 __clang_mm256_storeu_epi8
#define _mm256_mask_storeu_epi8 __clang_mm256_mask_storeu_epi8

#include_next <avx512vlbwintrin.h>

#undef _mm_mask_cvtepi16_storeu_epi8
#undef _mm_mask_cvtsepi16_storeu_epi8
#undef _mm_mask_cvtusepi16_storeu_epi8
#undef _mm256_mask_cvtepi16_storeu_epi8
#undef _mm256_mask_cvtsepi16_storeu_epi8
#undef _mm256_mask_cvtusepi16_storeu_epi8
#undef _mm_loadu_epi16
#undef _mm_mask_loadu_epi16
#undef _mm_maskz_loadu_epi16
#undef _mm256_loadu_epi16
#undef _mm256_mask_loadu_epi16
#undef _mm256_maskz_loadu_epi16
#undef _mm_loadu_epi8
#undef _mm_mask_loadu_epi8
#undef _mm_maskz_loadu_epi8
#undef _mm256_loadu_epi8
#undef _mm256_mask_loadu_epi8
#undef _mm256_maskz_loadu_epi8
#undef _mm_storeu_epi16
#undef _mm_mask_storeu_epi16
#undef _mm256_storeu_epi16
#undef _mm256_mask_storeu_epi16
#undef _mm_storeu_epi8
#undef _mm_mask_storeu_epi8
#undef _mm256_storeu_epi8
#undef _mm256_mask_storeu_epi8
#undef _mm_cmp_epi8_mask
#undef _mm_mask_cmp_epi8_mask
#undef _mm_cmp_epu8_mask
#undef _mm_mask_cmp_epu8_mask
#undef _mm256_cmp_epi8_mask
#undef _mm256_mask_cmp_epi8_mask
#undef _mm256_cmp_epu8_mask
#undef _mm256_mask_cmp_epu8_mask
#undef _mm_cmp_epi16_mask
#undef _mm_mask_cmp_epi16_mask
#undef _mm_cmp_epu16_mask
#undef _mm_mask_cmp_epu16_mask
#undef _mm256_cmp_epi16_mask
#undef _mm256_mask_cmp_epi16_mask
#undef _mm256_cmp_epu16_mask
#undef _mm256_mask_cmp_epu16_mask
#undef _mm_cmpeq_epi8_mask
#undef _mm_mask_cmpeq_epi8_mask
#undef _mm_cmpge_epi8_mask
#undef _mm_mask_cmpge_epi8_mask
#undef _mm_cmpgt_epi8_mask
#undef _mm_mask_cmpgt_epi8_mask
#undef _mm_cmple_epi8_mask
#undef _mm_mask_cmple_epi8_mask
#undef _mm_cmplt_epi8_mask
#undef _mm_mask_cmplt_epi8_mask
#undef _mm_cmpneq_epi8_mask
#undef _mm_mask_cmpneq_epi8_mask
#undef _mm256_cmpeq_epi8_mask
#undef _mm256_mask_cmpeq_epi8_mask
#undef _mm256_cmpge_epi8_mask
#undef _mm256_mask_cmpge_epi8_mask
#undef _mm256_cmpgt_epi8_mask
#undef _mm256_mask_cmpgt_epi8_mask
#undef _mm256_cmple_epi8_mask
#undef _mm256_mask_cmple_epi8_mask
#undef _mm256_cmplt_epi8_mask
#undef _mm256_mask_cmplt_epi8_mask
#undef _mm256_cmpneq_epi8_mask
#undef _mm256_mask_cmpneq_epi8_mask
#undef _mm_cmpeq_epu8_mask
#undef _mm_mask_cmpeq_epu8_mask
#undef _mm_cmpge_epu8_mask
#undef _mm_mask_cmpge_epu8_mask
#undef _mm_cmpgt_epu8_mask
#undef _mm_mask_cmpgt_epu8_mask
#undef _mm_cmple_epu8_mask
#undef _mm_mask_cmple_epu8_mask
#undef _mm_cmplt_epu8_mask
#undef _mm_mask_cmplt_epu8_mask
#undef _mm_cmpneq_epu8_mask
#undef _mm_mask_cmpneq_epu8_mask
#undef _mm256_cmpeq_epu8_mask
#undef _mm256_mask_cmpeq_epu8_mask
#undef _mm256_cmpge_epu8_mask
#undef _mm256_mask_cmpge_epu8_mask
#undef _mm256_cmpgt_epu8_mask
#undef _mm256_mask_cmpgt_epu8_mask
#undef _mm256_cmple_epu8_mask
#undef _mm256_mask_cmple_epu8_mask
#undef _mm256_cmplt_epu8_mask
#undef _mm256_mask_cmplt_epu8_mask
#undef _mm256_cmpneq_epu8_mask
#undef _mm256_mask_cmpneq_epu8_mask
#undef _mm_cmpeq_epi16_mask
#undef _mm_mask_cmpeq_epi16_mask
#undef _mm_cmpge_epi16_mask
#undef _mm_mask_cmpge_epi16_mask
#undef _mm_cmpgt_epi16_mask
#undef _mm_mask_cmpgt_epi16_mask
#undef _mm_cmple_epi16_mask
#undef _mm_mask_cmple_epi16_mask
#undef _mm_cmplt_epi16_mask
#undef _mm_mask_cmplt_epi16_mask
#undef _mm_cmpneq_epi16_mask
#undef _mm_mask_cmpneq_epi16_mask
#undef _mm256_cmpeq_epi16_mask
#undef _mm256_mask_cmpeq_epi16_mask
#undef _mm256_cmpge_epi16_mask
#undef _mm256_mask_cmpge_epi16_mask
#undef _mm256_cmpgt_epi16_mask
#undef _mm256_mask_cmpgt_epi16_mask
#undef _mm256_cmple_epi16_mask
#undef _mm256_mask_cmple_epi16_mask
#undef _mm256_cmplt_epi16_mask
#undef _mm256_mask_cmplt_epi16_mask
#undef _mm256_cmpneq_epi16_mask
#undef _mm256_mask_cmpneq_epi16_mask
#undef _mm_cmpeq_epu16_mask
#undef _mm_mask_cmpeq_epu16_mask
#undef _mm_cmpge_epu16_mask
#undef _mm_mask_cmpge_epu16_mask
#undef _mm_cmpgt_epu16_mask
#undef _mm_mask_cmpgt_epu16_mask
#undef _mm_cmple_epu16_mask
#undef _mm_mask_cmple_epu16_mask
#undef _mm_cmplt_epu16_mask
#undef _mm_mask_cmplt_epu16_mask
#undef _mm_cmpneq_epu16_mask
#undef _mm_mask_cmpneq_epu16_mask
#undef _mm256_cmpeq_epu16_mask
#undef _mm256_mask_cmpeq_epu16_mask
#undef _mm256_cmpge_epu16_mask
#undef _mm256_mask_cmpge_epu16_mask
#undef _mm256_cmpgt_epu16_mask
#undef _mm256_mask_cmpgt_epu16_mask
#undef _mm256_cmple_epu16_mask
#undef _mm256_mask_cmple_epu16_mask
#undef _mm256_cmplt_epu16_mask
#undef _mm256_mask_cmplt_epu16_mask
#undef _mm256_cmpneq_epu16_mask
#undef _mm256_mask_cmpneq_epu16_mask
#undef _mm_mask_shufflehi_epi16
#undef _mm_maskz_shufflehi_epi16
#undef _mm256_mask_shufflehi_epi16
#undef _mm256_maskz_shufflehi_epi16
#undef _mm_mask_shufflelo_epi16
#undef _mm_maskz_shufflelo_epi16
#undef _mm256_mask_shufflelo_epi16
#undef _mm256_maskz_shufflelo_epi16
#undef _mm_mask_alignr_epi8
#undef _mm_maskz_alignr_epi8
#undef _mm256_mask_alignr_epi8
#undef _mm256_maskz_alignr_epi8
#undef _mm_dbsad_epu8
#undef _mm_mask_dbsad_epu8
#undef _mm_maskz_dbsad_epu8
#undef _mm256_dbsad_epu8
#undef _mm256_mask_dbsad_epu8
#undef _mm256_maskz_dbsad_epu8

#pragma GCC system_header

__mmask16 _mm_cmp_epi8_mask(__m128i a, __m128i b, int c);
__mmask16 _mm_mask_cmp_epi8_mask(__mmask16 a, __m128i b, __m128i c, int d);
__mmask16 _mm_cmp_epu8_mask(__m128i a, __m128i b, int c);
__mmask16 _mm_mask_cmp_epu8_mask(__mmask16 a, __m128i b, __m128i c, int d);
__mmask32 _mm256_cmp_epi8_mask(__m256i a, __m256i b, int c);
__mmask32 _mm256_mask_cmp_epi8_mask(__mmask32 a, __m256i b, __m256i c, int d);
__mmask32 _mm256_cmp_epu8_mask(__m256i a, __m256i b, int c);
__mmask32 _mm256_mask_cmp_epu8_mask(__mmask32 a, __m256i b, __m256i c, int d);
__mmask8 _mm_cmp_epi16_mask(__m128i a, __m128i b, int c);
__mmask8 _mm_mask_cmp_epi16_mask(__mmask8 a, __m128i b, __m128i c, int d);
__mmask8 _mm_cmp_epu16_mask(__m128i a, __m128i b, int c);
__mmask8 _mm_mask_cmp_epu16_mask(__mmask8 a, __m128i b, __m128i c, int d);
__mmask16 _mm256_cmp_epi16_mask(__m256i a, __m256i b, int c);
__mmask16 _mm256_mask_cmp_epi16_mask(__mmask16 a, __m256i b, __m256i c, int d);
__mmask16 _mm256_cmp_epu16_mask(__m256i a, __m256i b, int c);
__mmask16 _mm256_mask_cmp_epu16_mask(__mmask16 a, __m256i b, __m256i c, int d);
__mmask16 _mm_cmpeq_epi8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpeq_epi8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmpge_epi8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpge_epi8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmpgt_epi8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpgt_epi8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmple_epi8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmple_epi8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmplt_epi8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmplt_epi8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmpneq_epi8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpneq_epi8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask32 _mm256_cmpeq_epi8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpeq_epi8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmpge_epi8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpge_epi8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmpgt_epi8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpgt_epi8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmple_epi8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmple_epi8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmplt_epi8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmplt_epi8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmpneq_epi8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpneq_epi8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask16 _mm_cmpeq_epu8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpeq_epu8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmpge_epu8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpge_epu8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmpgt_epu8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpgt_epu8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmple_epu8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmple_epu8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmplt_epu8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmplt_epu8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask16 _mm_cmpneq_epu8_mask(__m128i a, __m128i b);
__mmask16 _mm_mask_cmpneq_epu8_mask(__mmask16 a, __m128i b, __m128i c);
__mmask32 _mm256_cmpeq_epu8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpeq_epu8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmpge_epu8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpge_epu8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmpgt_epu8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpgt_epu8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmple_epu8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmple_epu8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmplt_epu8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmplt_epu8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask32 _mm256_cmpneq_epu8_mask(__m256i a, __m256i b);
__mmask32 _mm256_mask_cmpneq_epu8_mask(__mmask32 a, __m256i b, __m256i c);
__mmask8 _mm_cmpeq_epi16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpeq_epi16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpge_epi16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpge_epi16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpgt_epi16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpgt_epi16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmple_epi16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmple_epi16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmplt_epi16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmplt_epi16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpneq_epi16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpneq_epi16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask16 _mm256_cmpeq_epi16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpeq_epi16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmpge_epi16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpge_epi16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmpgt_epi16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpgt_epi16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmple_epi16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmple_epi16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmplt_epi16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmplt_epi16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmpneq_epi16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpneq_epi16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask8 _mm_cmpeq_epu16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpeq_epu16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpge_epu16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpge_epu16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpgt_epu16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpgt_epu16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmple_epu16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmple_epu16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmplt_epu16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmplt_epu16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpneq_epu16_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpneq_epu16_mask(__mmask8 a, __m128i b, __m128i c);
__mmask16 _mm256_cmpeq_epu16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpeq_epu16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmpge_epu16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpge_epu16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmpgt_epu16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpgt_epu16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmple_epu16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmple_epu16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmplt_epu16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmplt_epu16_mask(__mmask16 a, __m256i b, __m256i c);
__mmask16 _mm256_cmpneq_epu16_mask(__m256i a, __m256i b);
__mmask16 _mm256_mask_cmpneq_epu16_mask(__mmask16 a, __m256i b, __m256i c);
__m128i _mm_mask_shufflehi_epi16(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_shufflehi_epi16(__mmask8 a, __m128i b, int c);
__m256i _mm256_mask_shufflehi_epi16(__m256i a, __mmask16 b, __m256i c, int d);
__m256i _mm256_maskz_shufflehi_epi16(__mmask16 a, __m256i b, int c);
__m128i _mm_mask_shufflelo_epi16(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_shufflelo_epi16(__mmask8 a, __m128i b, int c);
__m256i _mm256_mask_shufflelo_epi16(__m256i a, __mmask16 b, __m256i c, int d);
__m256i _mm256_maskz_shufflelo_epi16(__mmask16 a, __m256i b, int c);
__m128i _mm_mask_alignr_epi8(__m128i a, __mmask16 b, __m128i c, __m128i d,
                             int e);
__m128i _mm_maskz_alignr_epi8(__mmask16 a, __m128i b, __m128i c, int d);
__m256i _mm256_mask_alignr_epi8(__m256i a, __mmask32 b, __m256i c, __m256i d,
                                int e);
__m256i _mm256_maskz_alignr_epi8(__mmask32 a, __m256i b, __m256i c, int d);
__m128i _mm_dbsad_epu8(__m128i a, __m128i b, int c);
__m128i _mm_mask_dbsad_epu8(__m128i a, __mmask8 b, __m128i c, __m128i d, int e);
__m128i _mm_maskz_dbsad_epu8(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_dbsad_epu8(__m256i a, __m256i b, int c);
__m256i _mm256_mask_dbsad_epu8(__m256i a, __mmask16 b, __m256i c, __m256i d,
                               int e);
__m256i _mm256_maskz_dbsad_epu8(__mmask16 a, __m256i b, __m256i c, int d);

# 334 "avx512vlbwintrin.h"
static inline void _mm_mask_cvtepi16_storeu_epi8(void *p, __mmask8 mask,
                                                 __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtepi16_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtsepi16_storeu_epi8(void *p, __mmask8 mask,
                                                  __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtsepi16_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtusepi16_storeu_epi8(void *p, __mmask8 mask,
                                                   __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtusepi16_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtepi16_storeu_epi8(void *p, __mmask16 mask,
                                                    __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtepi16_epi8(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtsepi16_storeu_epi8(void *p, __mmask16 mask,
                                                     __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtsepi16_epi8(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtusepi16_storeu_epi8(void *p, __mmask16 mask,
                                                      __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtusepi16_epi8(value);
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m128i _mm_loadu_epi16(const void *p) {
  __m128i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m128i _mm_mask_loadu_epi16(__m128i other, __mmask8 mask,
                                           const void *p) {
  __v8hi result = (__v8hi)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i _mm256_loadu_epi16(const void *p) {
  __m256i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m256i _mm256_mask_loadu_epi16(__m256i other, __mmask16 mask,
                                              const void *p) {
  __v16hi result = (__v16hi)other;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m128i _mm_loadu_epi8(const void *p) {
  __m128i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m128i _mm_mask_loadu_epi8(__m128i other, __mmask16 mask,
                                          const void *p) {
  __v16qi result = (__v16qi)other;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i _mm256_loadu_epi8(const void *p) {
  __m256i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m256i _mm256_mask_loadu_epi8(__m256i other, __mmask32 mask,
                                             const void *p) {
  __v32qi result = (__v32qi)other;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline void _mm_storeu_epi16(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_storeu_epi16(void *p, __mmask8 mask,
                                         __m128i value) {
  __v8hi lanes = (__v8hi)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_storeu_epi16(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_mask_storeu_epi16(void *p, __mmask16 mask,
                                            __m256i value) {
  __v16hi lanes = (__v16hi)value;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_storeu_epi8(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_storeu_epi8(void *p, __mmask16 mask,
                                        __m128i value) {
  __v16qi lanes = (__v16qi)value;
  for (int i = 0; i < 16; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_storeu_epi8(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_mask_storeu_epi8(void *p, __mmask32 mask,
                                           __m256i value) {
  __v32qi lanes = (__v32qi)value;
  for (int i = 0; i < 32; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m128i _mm_maskz_loadu_epi16(__mmask8 mask, const void *p) {
  return _mm_mask_loadu_epi16(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_loadu_epi16(__mmask16 mask, const void *p) {
  return _mm256_mask_loadu_epi16(_mm256_setzero_si256(), mask, p);
}

static inline __m128i _mm_maskz_loadu_epi8(__mmask16 mask, const void *p) {
  return _mm_mask_loadu_epi8(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_loadu_epi8(__mmask32 mask, const void *p) {
  return _mm256_mask_loadu_epi8(_mm256_setzero_si256(), mask, p);
}

#endif
