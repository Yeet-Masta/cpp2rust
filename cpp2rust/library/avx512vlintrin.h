// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VLINTRIN_H
#define CPP2RUST_LIBRARY_AVX512VLINTRIN_H

#define _mm256_and_epi32 __clang_mm256_and_epi32
#define _mm_and_epi32 __clang_mm_and_epi32
#define _mm256_andnot_epi32 __clang_mm256_andnot_epi32
#define _mm_andnot_epi32 __clang_mm_andnot_epi32
#define _mm256_and_epi64 __clang_mm256_and_epi64
#define _mm_and_epi64 __clang_mm_and_epi64
#define _mm256_andnot_epi64 __clang_mm256_andnot_epi64
#define _mm_andnot_epi64 __clang_mm_andnot_epi64
#define _mm_mask_compressstoreu_pd __clang_mm_mask_compressstoreu_pd
#define _mm256_mask_compressstoreu_pd __clang_mm256_mask_compressstoreu_pd
#define _mm_mask_compressstoreu_epi64 __clang_mm_mask_compressstoreu_epi64
#define _mm256_mask_compressstoreu_epi64 __clang_mm256_mask_compressstoreu_epi64
#define _mm_mask_compressstoreu_ps __clang_mm_mask_compressstoreu_ps
#define _mm256_mask_compressstoreu_ps __clang_mm256_mask_compressstoreu_ps
#define _mm_mask_compressstoreu_epi32 __clang_mm_mask_compressstoreu_epi32
#define _mm256_mask_compressstoreu_epi32 __clang_mm256_mask_compressstoreu_epi32
#define _mm_mask_cvtps_pd __clang_mm_mask_cvtps_pd
#define _mm_maskz_cvtps_pd __clang_mm_maskz_cvtps_pd
#define _mm256_mask_cvtps_pd __clang_mm256_mask_cvtps_pd
#define _mm256_maskz_cvtps_pd __clang_mm256_maskz_cvtps_pd
#define _mm_cvtepu32_ps __clang_mm_cvtepu32_ps
#define _mm_mask_cvtepu32_ps __clang_mm_mask_cvtepu32_ps
#define _mm_maskz_cvtepu32_ps __clang_mm_maskz_cvtepu32_ps
#define _mm256_cvtepu32_ps __clang_mm256_cvtepu32_ps
#define _mm256_mask_cvtepu32_ps __clang_mm256_mask_cvtepu32_ps
#define _mm256_maskz_cvtepu32_ps __clang_mm256_maskz_cvtepu32_ps
#define _mm_mask_expandloadu_pd __clang_mm_mask_expandloadu_pd
#define _mm_maskz_expandloadu_pd __clang_mm_maskz_expandloadu_pd
#define _mm256_mask_expandloadu_pd __clang_mm256_mask_expandloadu_pd
#define _mm256_maskz_expandloadu_pd __clang_mm256_maskz_expandloadu_pd
#define _mm_mask_expandloadu_epi64 __clang_mm_mask_expandloadu_epi64
#define _mm_maskz_expandloadu_epi64 __clang_mm_maskz_expandloadu_epi64
#define _mm256_mask_expandloadu_epi64 __clang_mm256_mask_expandloadu_epi64
#define _mm256_maskz_expandloadu_epi64 __clang_mm256_maskz_expandloadu_epi64
#define _mm_mask_expandloadu_ps __clang_mm_mask_expandloadu_ps
#define _mm_maskz_expandloadu_ps __clang_mm_maskz_expandloadu_ps
#define _mm256_mask_expandloadu_ps __clang_mm256_mask_expandloadu_ps
#define _mm256_maskz_expandloadu_ps __clang_mm256_maskz_expandloadu_ps
#define _mm_mask_expandloadu_epi32 __clang_mm_mask_expandloadu_epi32
#define _mm_maskz_expandloadu_epi32 __clang_mm_maskz_expandloadu_epi32
#define _mm256_mask_expandloadu_epi32 __clang_mm256_mask_expandloadu_epi32
#define _mm256_maskz_expandloadu_epi32 __clang_mm256_maskz_expandloadu_epi32
#define _mm_load_epi32 __clang_mm_load_epi32
#define _mm_mask_load_epi32 __clang_mm_mask_load_epi32
#define _mm_maskz_load_epi32 __clang_mm_maskz_load_epi32
#define _mm256_load_epi32 __clang_mm256_load_epi32
#define _mm256_mask_load_epi32 __clang_mm256_mask_load_epi32
#define _mm256_maskz_load_epi32 __clang_mm256_maskz_load_epi32
#define _mm_store_epi32 __clang_mm_store_epi32
#define _mm_mask_store_epi32 __clang_mm_mask_store_epi32
#define _mm256_store_epi32 __clang_mm256_store_epi32
#define _mm256_mask_store_epi32 __clang_mm256_mask_store_epi32
#define _mm_load_epi64 __clang_mm_load_epi64
#define _mm_mask_load_epi64 __clang_mm_mask_load_epi64
#define _mm_maskz_load_epi64 __clang_mm_maskz_load_epi64
#define _mm256_load_epi64 __clang_mm256_load_epi64
#define _mm256_mask_load_epi64 __clang_mm256_mask_load_epi64
#define _mm256_maskz_load_epi64 __clang_mm256_maskz_load_epi64
#define _mm_store_epi64 __clang_mm_store_epi64
#define _mm_mask_store_epi64 __clang_mm_mask_store_epi64
#define _mm256_store_epi64 __clang_mm256_store_epi64
#define _mm256_mask_store_epi64 __clang_mm256_mask_store_epi64
#define _mm_mask_load_pd __clang_mm_mask_load_pd
#define _mm_maskz_load_pd __clang_mm_maskz_load_pd
#define _mm256_mask_load_pd __clang_mm256_mask_load_pd
#define _mm256_maskz_load_pd __clang_mm256_maskz_load_pd
#define _mm_mask_load_ps __clang_mm_mask_load_ps
#define _mm_maskz_load_ps __clang_mm_maskz_load_ps
#define _mm256_mask_load_ps __clang_mm256_mask_load_ps
#define _mm256_maskz_load_ps __clang_mm256_maskz_load_ps
#define _mm_loadu_epi64 __clang_mm_loadu_epi64
#define _mm_mask_loadu_epi64 __clang_mm_mask_loadu_epi64
#define _mm_maskz_loadu_epi64 __clang_mm_maskz_loadu_epi64
#define _mm256_loadu_epi64 __clang_mm256_loadu_epi64
#define _mm256_mask_loadu_epi64 __clang_mm256_mask_loadu_epi64
#define _mm256_maskz_loadu_epi64 __clang_mm256_maskz_loadu_epi64
#define _mm_loadu_epi32 __clang_mm_loadu_epi32
#define _mm_mask_loadu_epi32 __clang_mm_mask_loadu_epi32
#define _mm_maskz_loadu_epi32 __clang_mm_maskz_loadu_epi32
#define _mm256_loadu_epi32 __clang_mm256_loadu_epi32
#define _mm256_mask_loadu_epi32 __clang_mm256_mask_loadu_epi32
#define _mm256_maskz_loadu_epi32 __clang_mm256_maskz_loadu_epi32
#define _mm_mask_loadu_pd __clang_mm_mask_loadu_pd
#define _mm_maskz_loadu_pd __clang_mm_maskz_loadu_pd
#define _mm256_mask_loadu_pd __clang_mm256_mask_loadu_pd
#define _mm256_maskz_loadu_pd __clang_mm256_maskz_loadu_pd
#define _mm_mask_loadu_ps __clang_mm_mask_loadu_ps
#define _mm_maskz_loadu_ps __clang_mm_maskz_loadu_ps
#define _mm256_mask_loadu_ps __clang_mm256_mask_loadu_ps
#define _mm256_maskz_loadu_ps __clang_mm256_maskz_loadu_ps
#define _mm_mask_store_pd __clang_mm_mask_store_pd
#define _mm256_mask_store_pd __clang_mm256_mask_store_pd
#define _mm_mask_store_ps __clang_mm_mask_store_ps
#define _mm256_mask_store_ps __clang_mm256_mask_store_ps
#define _mm_storeu_epi64 __clang_mm_storeu_epi64
#define _mm_mask_storeu_epi64 __clang_mm_mask_storeu_epi64
#define _mm256_storeu_epi64 __clang_mm256_storeu_epi64
#define _mm256_mask_storeu_epi64 __clang_mm256_mask_storeu_epi64
#define _mm_storeu_epi32 __clang_mm_storeu_epi32
#define _mm_mask_storeu_epi32 __clang_mm_mask_storeu_epi32
#define _mm256_storeu_epi32 __clang_mm256_storeu_epi32
#define _mm256_mask_storeu_epi32 __clang_mm256_mask_storeu_epi32
#define _mm_mask_storeu_pd __clang_mm_mask_storeu_pd
#define _mm256_mask_storeu_pd __clang_mm256_mask_storeu_pd
#define _mm_mask_storeu_ps __clang_mm_mask_storeu_ps
#define _mm256_mask_storeu_ps __clang_mm256_mask_storeu_ps
#define _mm_mask_cvtsepi32_storeu_epi8 __clang_mm_mask_cvtsepi32_storeu_epi8
#define _mm256_mask_cvtsepi32_storeu_epi8                                      \
  __clang_mm256_mask_cvtsepi32_storeu_epi8
#define _mm_mask_cvtsepi32_storeu_epi16 __clang_mm_mask_cvtsepi32_storeu_epi16
#define _mm256_mask_cvtsepi32_storeu_epi16                                     \
  __clang_mm256_mask_cvtsepi32_storeu_epi16
#define _mm_mask_cvtsepi64_storeu_epi8 __clang_mm_mask_cvtsepi64_storeu_epi8
#define _mm256_mask_cvtsepi64_storeu_epi8                                      \
  __clang_mm256_mask_cvtsepi64_storeu_epi8
#define _mm_mask_cvtsepi64_storeu_epi32 __clang_mm_mask_cvtsepi64_storeu_epi32
#define _mm256_mask_cvtsepi64_storeu_epi32                                     \
  __clang_mm256_mask_cvtsepi64_storeu_epi32
#define _mm_mask_cvtsepi64_storeu_epi16 __clang_mm_mask_cvtsepi64_storeu_epi16
#define _mm256_mask_cvtsepi64_storeu_epi16                                     \
  __clang_mm256_mask_cvtsepi64_storeu_epi16
#define _mm_mask_cvtusepi32_storeu_epi8 __clang_mm_mask_cvtusepi32_storeu_epi8
#define _mm256_mask_cvtusepi32_storeu_epi8                                     \
  __clang_mm256_mask_cvtusepi32_storeu_epi8
#define _mm_mask_cvtusepi32_storeu_epi16 __clang_mm_mask_cvtusepi32_storeu_epi16
#define _mm256_mask_cvtusepi32_storeu_epi16                                    \
  __clang_mm256_mask_cvtusepi32_storeu_epi16
#define _mm_mask_cvtusepi64_storeu_epi8 __clang_mm_mask_cvtusepi64_storeu_epi8
#define _mm256_mask_cvtusepi64_storeu_epi8                                     \
  __clang_mm256_mask_cvtusepi64_storeu_epi8
#define _mm_mask_cvtusepi64_storeu_epi32 __clang_mm_mask_cvtusepi64_storeu_epi32
#define _mm256_mask_cvtusepi64_storeu_epi32                                    \
  __clang_mm256_mask_cvtusepi64_storeu_epi32
#define _mm_mask_cvtusepi64_storeu_epi16 __clang_mm_mask_cvtusepi64_storeu_epi16
#define _mm256_mask_cvtusepi64_storeu_epi16                                    \
  __clang_mm256_mask_cvtusepi64_storeu_epi16
#define _mm_mask_cvtepi32_storeu_epi8 __clang_mm_mask_cvtepi32_storeu_epi8
#define _mm256_mask_cvtepi32_storeu_epi8 __clang_mm256_mask_cvtepi32_storeu_epi8
#define _mm_mask_cvtepi32_storeu_epi16 __clang_mm_mask_cvtepi32_storeu_epi16
#define _mm256_mask_cvtepi32_storeu_epi16                                      \
  __clang_mm256_mask_cvtepi32_storeu_epi16
#define _mm_mask_cvtepi64_storeu_epi8 __clang_mm_mask_cvtepi64_storeu_epi8
#define _mm256_mask_cvtepi64_storeu_epi8 __clang_mm256_mask_cvtepi64_storeu_epi8
#define _mm_mask_cvtepi64_storeu_epi32 __clang_mm_mask_cvtepi64_storeu_epi32
#define _mm256_mask_cvtepi64_storeu_epi32                                      \
  __clang_mm256_mask_cvtepi64_storeu_epi32
#define _mm_mask_cvtepi64_storeu_epi16 __clang_mm_mask_cvtepi64_storeu_epi16
#define _mm256_mask_cvtepi64_storeu_epi16                                      \
  __clang_mm256_mask_cvtepi64_storeu_epi16

#include_next <avx512vlintrin.h>

#undef _mm256_and_epi32
#undef _mm_and_epi32
#undef _mm256_andnot_epi32
#undef _mm_andnot_epi32
#undef _mm256_and_epi64
#undef _mm_and_epi64
#undef _mm256_andnot_epi64
#undef _mm_andnot_epi64
#undef _mm_mask_compressstoreu_pd
#undef _mm256_mask_compressstoreu_pd
#undef _mm_mask_compressstoreu_epi64
#undef _mm256_mask_compressstoreu_epi64
#undef _mm_mask_compressstoreu_ps
#undef _mm256_mask_compressstoreu_ps
#undef _mm_mask_compressstoreu_epi32
#undef _mm256_mask_compressstoreu_epi32
#undef _mm_mask_cvtps_pd
#undef _mm_maskz_cvtps_pd
#undef _mm256_mask_cvtps_pd
#undef _mm256_maskz_cvtps_pd
#undef _mm_cvtepu32_ps
#undef _mm_mask_cvtepu32_ps
#undef _mm_maskz_cvtepu32_ps
#undef _mm256_cvtepu32_ps
#undef _mm256_mask_cvtepu32_ps
#undef _mm256_maskz_cvtepu32_ps
#undef _mm_mask_expandloadu_pd
#undef _mm_maskz_expandloadu_pd
#undef _mm256_mask_expandloadu_pd
#undef _mm256_maskz_expandloadu_pd
#undef _mm_mask_expandloadu_epi64
#undef _mm_maskz_expandloadu_epi64
#undef _mm256_mask_expandloadu_epi64
#undef _mm256_maskz_expandloadu_epi64
#undef _mm_mask_expandloadu_ps
#undef _mm_maskz_expandloadu_ps
#undef _mm256_mask_expandloadu_ps
#undef _mm256_maskz_expandloadu_ps
#undef _mm_mask_expandloadu_epi32
#undef _mm_maskz_expandloadu_epi32
#undef _mm256_mask_expandloadu_epi32
#undef _mm256_maskz_expandloadu_epi32
#undef _mm_load_epi32
#undef _mm_mask_load_epi32
#undef _mm_maskz_load_epi32
#undef _mm256_load_epi32
#undef _mm256_mask_load_epi32
#undef _mm256_maskz_load_epi32
#undef _mm_store_epi32
#undef _mm_mask_store_epi32
#undef _mm256_store_epi32
#undef _mm256_mask_store_epi32
#undef _mm_load_epi64
#undef _mm_mask_load_epi64
#undef _mm_maskz_load_epi64
#undef _mm256_load_epi64
#undef _mm256_mask_load_epi64
#undef _mm256_maskz_load_epi64
#undef _mm_store_epi64
#undef _mm_mask_store_epi64
#undef _mm256_store_epi64
#undef _mm256_mask_store_epi64
#undef _mm_mask_load_pd
#undef _mm_maskz_load_pd
#undef _mm256_mask_load_pd
#undef _mm256_maskz_load_pd
#undef _mm_mask_load_ps
#undef _mm_maskz_load_ps
#undef _mm256_mask_load_ps
#undef _mm256_maskz_load_ps
#undef _mm_loadu_epi64
#undef _mm_mask_loadu_epi64
#undef _mm_maskz_loadu_epi64
#undef _mm256_loadu_epi64
#undef _mm256_mask_loadu_epi64
#undef _mm256_maskz_loadu_epi64
#undef _mm_loadu_epi32
#undef _mm_mask_loadu_epi32
#undef _mm_maskz_loadu_epi32
#undef _mm256_loadu_epi32
#undef _mm256_mask_loadu_epi32
#undef _mm256_maskz_loadu_epi32
#undef _mm_mask_loadu_pd
#undef _mm_maskz_loadu_pd
#undef _mm256_mask_loadu_pd
#undef _mm256_maskz_loadu_pd
#undef _mm_mask_loadu_ps
#undef _mm_maskz_loadu_ps
#undef _mm256_mask_loadu_ps
#undef _mm256_maskz_loadu_ps
#undef _mm_mask_store_pd
#undef _mm256_mask_store_pd
#undef _mm_mask_store_ps
#undef _mm256_mask_store_ps
#undef _mm_storeu_epi64
#undef _mm_mask_storeu_epi64
#undef _mm256_storeu_epi64
#undef _mm256_mask_storeu_epi64
#undef _mm_storeu_epi32
#undef _mm_mask_storeu_epi32
#undef _mm256_storeu_epi32
#undef _mm256_mask_storeu_epi32
#undef _mm_mask_storeu_pd
#undef _mm256_mask_storeu_pd
#undef _mm_mask_storeu_ps
#undef _mm256_mask_storeu_ps
#undef _mm_mask_cvtsepi32_storeu_epi8
#undef _mm256_mask_cvtsepi32_storeu_epi8
#undef _mm_mask_cvtsepi32_storeu_epi16
#undef _mm256_mask_cvtsepi32_storeu_epi16
#undef _mm_mask_cvtsepi64_storeu_epi8
#undef _mm256_mask_cvtsepi64_storeu_epi8
#undef _mm_mask_cvtsepi64_storeu_epi32
#undef _mm256_mask_cvtsepi64_storeu_epi32
#undef _mm_mask_cvtsepi64_storeu_epi16
#undef _mm256_mask_cvtsepi64_storeu_epi16
#undef _mm_mask_cvtusepi32_storeu_epi8
#undef _mm256_mask_cvtusepi32_storeu_epi8
#undef _mm_mask_cvtusepi32_storeu_epi16
#undef _mm256_mask_cvtusepi32_storeu_epi16
#undef _mm_mask_cvtusepi64_storeu_epi8
#undef _mm256_mask_cvtusepi64_storeu_epi8
#undef _mm_mask_cvtusepi64_storeu_epi32
#undef _mm256_mask_cvtusepi64_storeu_epi32
#undef _mm_mask_cvtusepi64_storeu_epi16
#undef _mm256_mask_cvtusepi64_storeu_epi16
#undef _mm_mask_cvtepi32_storeu_epi8
#undef _mm256_mask_cvtepi32_storeu_epi8
#undef _mm_mask_cvtepi32_storeu_epi16
#undef _mm256_mask_cvtepi32_storeu_epi16
#undef _mm_mask_cvtepi64_storeu_epi8
#undef _mm256_mask_cvtepi64_storeu_epi8
#undef _mm_mask_cvtepi64_storeu_epi32
#undef _mm256_mask_cvtepi64_storeu_epi32
#undef _mm_mask_cvtepi64_storeu_epi16
#undef _mm256_mask_cvtepi64_storeu_epi16
#undef _mm_cmpeq_epi32_mask
#undef _mm_mask_cmpeq_epi32_mask
#undef _mm_cmpge_epi32_mask
#undef _mm_mask_cmpge_epi32_mask
#undef _mm_cmpgt_epi32_mask
#undef _mm_mask_cmpgt_epi32_mask
#undef _mm_cmple_epi32_mask
#undef _mm_mask_cmple_epi32_mask
#undef _mm_cmplt_epi32_mask
#undef _mm_mask_cmplt_epi32_mask
#undef _mm_cmpneq_epi32_mask
#undef _mm_mask_cmpneq_epi32_mask
#undef _mm256_cmpeq_epi32_mask
#undef _mm256_mask_cmpeq_epi32_mask
#undef _mm256_cmpge_epi32_mask
#undef _mm256_mask_cmpge_epi32_mask
#undef _mm256_cmpgt_epi32_mask
#undef _mm256_mask_cmpgt_epi32_mask
#undef _mm256_cmple_epi32_mask
#undef _mm256_mask_cmple_epi32_mask
#undef _mm256_cmplt_epi32_mask
#undef _mm256_mask_cmplt_epi32_mask
#undef _mm256_cmpneq_epi32_mask
#undef _mm256_mask_cmpneq_epi32_mask
#undef _mm_cmpeq_epu32_mask
#undef _mm_mask_cmpeq_epu32_mask
#undef _mm_cmpge_epu32_mask
#undef _mm_mask_cmpge_epu32_mask
#undef _mm_cmpgt_epu32_mask
#undef _mm_mask_cmpgt_epu32_mask
#undef _mm_cmple_epu32_mask
#undef _mm_mask_cmple_epu32_mask
#undef _mm_cmplt_epu32_mask
#undef _mm_mask_cmplt_epu32_mask
#undef _mm_cmpneq_epu32_mask
#undef _mm_mask_cmpneq_epu32_mask
#undef _mm256_cmpeq_epu32_mask
#undef _mm256_mask_cmpeq_epu32_mask
#undef _mm256_cmpge_epu32_mask
#undef _mm256_mask_cmpge_epu32_mask
#undef _mm256_cmpgt_epu32_mask
#undef _mm256_mask_cmpgt_epu32_mask
#undef _mm256_cmple_epu32_mask
#undef _mm256_mask_cmple_epu32_mask
#undef _mm256_cmplt_epu32_mask
#undef _mm256_mask_cmplt_epu32_mask
#undef _mm256_cmpneq_epu32_mask
#undef _mm256_mask_cmpneq_epu32_mask
#undef _mm_cmpeq_epi64_mask
#undef _mm_mask_cmpeq_epi64_mask
#undef _mm_cmpge_epi64_mask
#undef _mm_mask_cmpge_epi64_mask
#undef _mm_cmpgt_epi64_mask
#undef _mm_mask_cmpgt_epi64_mask
#undef _mm_cmple_epi64_mask
#undef _mm_mask_cmple_epi64_mask
#undef _mm_cmplt_epi64_mask
#undef _mm_mask_cmplt_epi64_mask
#undef _mm_cmpneq_epi64_mask
#undef _mm_mask_cmpneq_epi64_mask
#undef _mm256_cmpeq_epi64_mask
#undef _mm256_mask_cmpeq_epi64_mask
#undef _mm256_cmpge_epi64_mask
#undef _mm256_mask_cmpge_epi64_mask
#undef _mm256_cmpgt_epi64_mask
#undef _mm256_mask_cmpgt_epi64_mask
#undef _mm256_cmple_epi64_mask
#undef _mm256_mask_cmple_epi64_mask
#undef _mm256_cmplt_epi64_mask
#undef _mm256_mask_cmplt_epi64_mask
#undef _mm256_cmpneq_epi64_mask
#undef _mm256_mask_cmpneq_epi64_mask
#undef _mm_cmpeq_epu64_mask
#undef _mm_mask_cmpeq_epu64_mask
#undef _mm_cmpge_epu64_mask
#undef _mm_mask_cmpge_epu64_mask
#undef _mm_cmpgt_epu64_mask
#undef _mm_mask_cmpgt_epu64_mask
#undef _mm_cmple_epu64_mask
#undef _mm_mask_cmple_epu64_mask
#undef _mm_cmplt_epu64_mask
#undef _mm_mask_cmplt_epu64_mask
#undef _mm_cmpneq_epu64_mask
#undef _mm_mask_cmpneq_epu64_mask
#undef _mm256_cmpeq_epu64_mask
#undef _mm256_mask_cmpeq_epu64_mask
#undef _mm256_cmpge_epu64_mask
#undef _mm256_mask_cmpge_epu64_mask
#undef _mm256_cmpgt_epu64_mask
#undef _mm256_mask_cmpgt_epu64_mask
#undef _mm256_cmple_epu64_mask
#undef _mm256_mask_cmple_epu64_mask
#undef _mm256_cmplt_epu64_mask
#undef _mm256_mask_cmplt_epu64_mask
#undef _mm256_cmpneq_epu64_mask
#undef _mm256_mask_cmpneq_epu64_mask
#undef _mm_cmp_epi32_mask
#undef _mm_mask_cmp_epi32_mask
#undef _mm_cmp_epu32_mask
#undef _mm_mask_cmp_epu32_mask
#undef _mm256_cmp_epi32_mask
#undef _mm256_mask_cmp_epi32_mask
#undef _mm256_cmp_epu32_mask
#undef _mm256_mask_cmp_epu32_mask
#undef _mm_cmp_epi64_mask
#undef _mm_mask_cmp_epi64_mask
#undef _mm_cmp_epu64_mask
#undef _mm_mask_cmp_epu64_mask
#undef _mm256_cmp_epi64_mask
#undef _mm256_mask_cmp_epi64_mask
#undef _mm256_cmp_epu64_mask
#undef _mm256_mask_cmp_epu64_mask
#undef _mm256_cmp_ps_mask
#undef _mm256_mask_cmp_ps_mask
#undef _mm256_cmp_pd_mask
#undef _mm256_mask_cmp_pd_mask
#undef _mm_cmp_ps_mask
#undef _mm_mask_cmp_ps_mask
#undef _mm_cmp_pd_mask
#undef _mm_mask_cmp_pd_mask
#undef _mm_roundscale_pd
#undef _mm_mask_roundscale_pd
#undef _mm_maskz_roundscale_pd
#undef _mm256_roundscale_pd
#undef _mm256_mask_roundscale_pd
#undef _mm256_maskz_roundscale_pd
#undef _mm_roundscale_ps
#undef _mm_mask_roundscale_ps
#undef _mm_maskz_roundscale_ps
#undef _mm256_roundscale_ps
#undef _mm256_mask_roundscale_ps
#undef _mm256_maskz_roundscale_ps
#undef _mm_i64scatter_pd
#undef _mm_mask_i64scatter_pd
#undef _mm_i64scatter_epi64
#undef _mm_mask_i64scatter_epi64
#undef _mm256_i64scatter_pd
#undef _mm256_mask_i64scatter_pd
#undef _mm256_i64scatter_epi64
#undef _mm256_mask_i64scatter_epi64
#undef _mm_i64scatter_ps
#undef _mm_mask_i64scatter_ps
#undef _mm_i64scatter_epi32
#undef _mm_mask_i64scatter_epi32
#undef _mm256_i64scatter_ps
#undef _mm256_mask_i64scatter_ps
#undef _mm256_i64scatter_epi32
#undef _mm256_mask_i64scatter_epi32
#undef _mm_i32scatter_pd
#undef _mm_mask_i32scatter_pd
#undef _mm_i32scatter_epi64
#undef _mm_mask_i32scatter_epi64
#undef _mm256_i32scatter_pd
#undef _mm256_mask_i32scatter_pd
#undef _mm256_i32scatter_epi64
#undef _mm256_mask_i32scatter_epi64
#undef _mm_i32scatter_ps
#undef _mm_mask_i32scatter_ps
#undef _mm_i32scatter_epi32
#undef _mm_mask_i32scatter_epi32
#undef _mm256_i32scatter_ps
#undef _mm256_mask_i32scatter_ps
#undef _mm256_i32scatter_epi32
#undef _mm256_mask_i32scatter_epi32
#undef _mm_rol_epi32
#undef _mm_mask_rol_epi32
#undef _mm_maskz_rol_epi32
#undef _mm256_rol_epi32
#undef _mm256_mask_rol_epi32
#undef _mm256_maskz_rol_epi32
#undef _mm_rol_epi64
#undef _mm_mask_rol_epi64
#undef _mm_maskz_rol_epi64
#undef _mm256_rol_epi64
#undef _mm256_mask_rol_epi64
#undef _mm256_maskz_rol_epi64
#undef _mm_ror_epi32
#undef _mm_mask_ror_epi32
#undef _mm_maskz_ror_epi32
#undef _mm256_ror_epi32
#undef _mm256_mask_ror_epi32
#undef _mm256_maskz_ror_epi32
#undef _mm_ror_epi64
#undef _mm_mask_ror_epi64
#undef _mm_maskz_ror_epi64
#undef _mm256_ror_epi64
#undef _mm256_mask_ror_epi64
#undef _mm256_maskz_ror_epi64
#undef _mm_fixupimm_pd
#undef _mm_mask_fixupimm_pd
#undef _mm_maskz_fixupimm_pd
#undef _mm256_fixupimm_pd
#undef _mm256_mask_fixupimm_pd
#undef _mm256_maskz_fixupimm_pd
#undef _mm_fixupimm_ps
#undef _mm_mask_fixupimm_ps
#undef _mm_maskz_fixupimm_ps
#undef _mm256_fixupimm_ps
#undef _mm256_mask_fixupimm_ps
#undef _mm256_maskz_fixupimm_ps
#undef _mm_mask_permute_pd
#undef _mm_maskz_permute_pd
#undef _mm256_mask_permute_pd
#undef _mm256_maskz_permute_pd
#undef _mm_mask_permute_ps
#undef _mm_maskz_permute_ps
#undef _mm256_mask_permute_ps
#undef _mm256_maskz_permute_ps
#undef _mm_ternarylogic_epi32
#undef _mm_mask_ternarylogic_epi32
#undef _mm_maskz_ternarylogic_epi32
#undef _mm256_ternarylogic_epi32
#undef _mm256_mask_ternarylogic_epi32
#undef _mm256_maskz_ternarylogic_epi32
#undef _mm_ternarylogic_epi64
#undef _mm_mask_ternarylogic_epi64
#undef _mm_maskz_ternarylogic_epi64
#undef _mm256_ternarylogic_epi64
#undef _mm256_mask_ternarylogic_epi64
#undef _mm256_maskz_ternarylogic_epi64
#undef _mm256_shuffle_f32x4
#undef _mm256_mask_shuffle_f32x4
#undef _mm256_maskz_shuffle_f32x4
#undef _mm256_shuffle_f64x2
#undef _mm256_mask_shuffle_f64x2
#undef _mm256_maskz_shuffle_f64x2
#undef _mm256_shuffle_i32x4
#undef _mm256_mask_shuffle_i32x4
#undef _mm256_maskz_shuffle_i32x4
#undef _mm256_shuffle_i64x2
#undef _mm256_mask_shuffle_i64x2
#undef _mm256_maskz_shuffle_i64x2
#undef _mm_mask_shuffle_pd
#undef _mm_maskz_shuffle_pd
#undef _mm256_mask_shuffle_pd
#undef _mm256_maskz_shuffle_pd
#undef _mm_mask_shuffle_ps
#undef _mm_maskz_shuffle_ps
#undef _mm256_mask_shuffle_ps
#undef _mm256_maskz_shuffle_ps
#undef _mm256_extractf32x4_ps
#undef _mm256_mask_extractf32x4_ps
#undef _mm256_maskz_extractf32x4_ps
#undef _mm256_extracti32x4_epi32
#undef _mm256_mask_extracti32x4_epi32
#undef _mm256_maskz_extracti32x4_epi32
#undef _mm256_insertf32x4
#undef _mm256_mask_insertf32x4
#undef _mm256_maskz_insertf32x4
#undef _mm256_inserti32x4
#undef _mm256_mask_inserti32x4
#undef _mm256_maskz_inserti32x4
#undef _mm_getmant_pd
#undef _mm_mask_getmant_pd
#undef _mm_maskz_getmant_pd
#undef _mm256_getmant_pd
#undef _mm256_mask_getmant_pd
#undef _mm256_maskz_getmant_pd
#undef _mm_getmant_ps
#undef _mm_mask_getmant_ps
#undef _mm_maskz_getmant_ps
#undef _mm256_getmant_ps
#undef _mm256_mask_getmant_ps
#undef _mm256_maskz_getmant_ps
#undef _mm_mmask_i64gather_pd
#undef _mm_mmask_i64gather_epi64
#undef _mm256_mmask_i64gather_pd
#undef _mm256_mmask_i64gather_epi64
#undef _mm_mmask_i64gather_ps
#undef _mm_mmask_i64gather_epi32
#undef _mm256_mmask_i64gather_ps
#undef _mm256_mmask_i64gather_epi32
#undef _mm_mmask_i32gather_pd
#undef _mm_mmask_i32gather_epi64
#undef _mm256_mmask_i32gather_pd
#undef _mm256_mmask_i32gather_epi64
#undef _mm_mmask_i32gather_ps
#undef _mm_mmask_i32gather_epi32
#undef _mm256_mmask_i32gather_ps
#undef _mm256_mmask_i32gather_epi32
#undef _mm256_permutex_pd
#undef _mm256_mask_permutex_pd
#undef _mm256_maskz_permutex_pd
#undef _mm256_permutex_epi64
#undef _mm256_mask_permutex_epi64
#undef _mm256_maskz_permutex_epi64
#undef _mm256_permutexvar_ps
#undef _mm256_permutexvar_epi32
#undef _mm_alignr_epi32
#undef _mm_mask_alignr_epi32
#undef _mm_maskz_alignr_epi32
#undef _mm256_alignr_epi32
#undef _mm256_mask_alignr_epi32
#undef _mm256_maskz_alignr_epi32
#undef _mm_alignr_epi64
#undef _mm_mask_alignr_epi64
#undef _mm_maskz_alignr_epi64
#undef _mm256_alignr_epi64
#undef _mm256_mask_alignr_epi64
#undef _mm256_maskz_alignr_epi64
#undef _mm256_mask_shuffle_epi32
#undef _mm256_maskz_shuffle_epi32
#undef _mm_mask_shuffle_epi32
#undef _mm_maskz_shuffle_epi32
#undef _mm_mask_cvt_roundps_ph
#undef _mm_maskz_cvt_roundps_ph
#undef _mm256_mask_cvt_roundps_ph
#undef _mm256_maskz_cvt_roundps_ph

#pragma GCC system_header

__mmask8 _mm_cmpeq_epi32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpeq_epi32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpge_epi32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpge_epi32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpgt_epi32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpgt_epi32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmple_epi32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmple_epi32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmplt_epi32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmplt_epi32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpneq_epi32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpneq_epi32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm256_cmpeq_epi32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpeq_epi32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpge_epi32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpge_epi32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpgt_epi32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpgt_epi32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmple_epi32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmple_epi32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmplt_epi32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmplt_epi32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpneq_epi32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpneq_epi32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm_cmpeq_epu32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpeq_epu32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpge_epu32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpge_epu32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpgt_epu32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpgt_epu32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmple_epu32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmple_epu32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmplt_epu32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmplt_epu32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpneq_epu32_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpneq_epu32_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm256_cmpeq_epu32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpeq_epu32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpge_epu32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpge_epu32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpgt_epu32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpgt_epu32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmple_epu32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmple_epu32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmplt_epu32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmplt_epu32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpneq_epu32_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpneq_epu32_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm_cmpeq_epi64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpeq_epi64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpge_epi64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpge_epi64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpgt_epi64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpgt_epi64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmple_epi64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmple_epi64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmplt_epi64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmplt_epi64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpneq_epi64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpneq_epi64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm256_cmpeq_epi64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpeq_epi64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpge_epi64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpge_epi64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpgt_epi64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpgt_epi64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmple_epi64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmple_epi64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmplt_epi64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmplt_epi64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpneq_epi64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpneq_epi64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm_cmpeq_epu64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpeq_epu64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpge_epu64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpge_epu64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpgt_epu64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpgt_epu64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmple_epu64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmple_epu64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmplt_epu64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmplt_epu64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm_cmpneq_epu64_mask(__m128i a, __m128i b);
__mmask8 _mm_mask_cmpneq_epu64_mask(__mmask8 a, __m128i b, __m128i c);
__mmask8 _mm256_cmpeq_epu64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpeq_epu64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpge_epu64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpge_epu64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpgt_epu64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpgt_epu64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmple_epu64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmple_epu64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmplt_epu64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmplt_epu64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm256_cmpneq_epu64_mask(__m256i a, __m256i b);
__mmask8 _mm256_mask_cmpneq_epu64_mask(__mmask8 a, __m256i b, __m256i c);
__mmask8 _mm_cmp_epi32_mask(__m128i a, __m128i b, int c);
__mmask8 _mm_mask_cmp_epi32_mask(__mmask8 a, __m128i b, __m128i c, int d);
__mmask8 _mm_cmp_epu32_mask(__m128i a, __m128i b, int c);
__mmask8 _mm_mask_cmp_epu32_mask(__mmask8 a, __m128i b, __m128i c, int d);
__mmask8 _mm256_cmp_epi32_mask(__m256i a, __m256i b, int c);
__mmask8 _mm256_mask_cmp_epi32_mask(__mmask8 a, __m256i b, __m256i c, int d);
__mmask8 _mm256_cmp_epu32_mask(__m256i a, __m256i b, int c);
__mmask8 _mm256_mask_cmp_epu32_mask(__mmask8 a, __m256i b, __m256i c, int d);
__mmask8 _mm_cmp_epi64_mask(__m128i a, __m128i b, int c);
__mmask8 _mm_mask_cmp_epi64_mask(__mmask8 a, __m128i b, __m128i c, int d);
__mmask8 _mm_cmp_epu64_mask(__m128i a, __m128i b, int c);
__mmask8 _mm_mask_cmp_epu64_mask(__mmask8 a, __m128i b, __m128i c, int d);
__mmask8 _mm256_cmp_epi64_mask(__m256i a, __m256i b, int c);
__mmask8 _mm256_mask_cmp_epi64_mask(__mmask8 a, __m256i b, __m256i c, int d);
__mmask8 _mm256_cmp_epu64_mask(__m256i a, __m256i b, int c);
__mmask8 _mm256_mask_cmp_epu64_mask(__mmask8 a, __m256i b, __m256i c, int d);
__mmask8 _mm256_cmp_ps_mask(__m256 a, __m256 b, int c);
__mmask8 _mm256_mask_cmp_ps_mask(__mmask8 a, __m256 b, __m256 c, int d);
__mmask8 _mm256_cmp_pd_mask(__m256d a, __m256d b, int c);
__mmask8 _mm256_mask_cmp_pd_mask(__mmask8 a, __m256d b, __m256d c, int d);
__mmask8 _mm_cmp_ps_mask(__m128 a, __m128 b, int c);
__mmask8 _mm_mask_cmp_ps_mask(__mmask8 a, __m128 b, __m128 c, int d);
__mmask8 _mm_cmp_pd_mask(__m128d a, __m128d b, int c);
__mmask8 _mm_mask_cmp_pd_mask(__mmask8 a, __m128d b, __m128d c, int d);
__m128d _mm_roundscale_pd(__m128d a, int b);
__m128d _mm_mask_roundscale_pd(__m128d a, __mmask8 b, __m128d c, int d);
__m128d _mm_maskz_roundscale_pd(__mmask8 a, __m128d b, int c);
__m256d _mm256_roundscale_pd(__m256d a, int b);
__m256d _mm256_mask_roundscale_pd(__m256d a, __mmask8 b, __m256d c, int d);
__m256d _mm256_maskz_roundscale_pd(__mmask8 a, __m256d b, int c);
__m128 _mm_roundscale_ps(__m128 a, int b);
__m128 _mm_mask_roundscale_ps(__m128 a, __mmask8 b, __m128 c, int d);
__m128 _mm_maskz_roundscale_ps(__mmask8 a, __m128 b, int c);
__m256 _mm256_roundscale_ps(__m256 a, int b);
__m256 _mm256_mask_roundscale_ps(__m256 a, __mmask8 b, __m256 c, int d);
__m256 _mm256_maskz_roundscale_ps(__mmask8 a, __m256 b, int c);
__m128i _mm_rol_epi32(__m128i a, int b);
__m128i _mm_mask_rol_epi32(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_rol_epi32(__mmask8 a, __m128i b, int c);
__m256i _mm256_rol_epi32(__m256i a, int b);
__m256i _mm256_mask_rol_epi32(__m256i a, __mmask8 b, __m256i c, int d);
__m256i _mm256_maskz_rol_epi32(__mmask8 a, __m256i b, int c);
__m128i _mm_rol_epi64(__m128i a, int b);
__m128i _mm_mask_rol_epi64(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_rol_epi64(__mmask8 a, __m128i b, int c);
__m256i _mm256_rol_epi64(__m256i a, int b);
__m256i _mm256_mask_rol_epi64(__m256i a, __mmask8 b, __m256i c, int d);
__m256i _mm256_maskz_rol_epi64(__mmask8 a, __m256i b, int c);
__m128i _mm_ror_epi32(__m128i a, int b);
__m128i _mm_mask_ror_epi32(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_ror_epi32(__mmask8 a, __m128i b, int c);
__m256i _mm256_ror_epi32(__m256i a, int b);
__m256i _mm256_mask_ror_epi32(__m256i a, __mmask8 b, __m256i c, int d);
__m256i _mm256_maskz_ror_epi32(__mmask8 a, __m256i b, int c);
__m128i _mm_ror_epi64(__m128i a, int b);
__m128i _mm_mask_ror_epi64(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_ror_epi64(__mmask8 a, __m128i b, int c);
__m256i _mm256_ror_epi64(__m256i a, int b);
__m256i _mm256_mask_ror_epi64(__m256i a, __mmask8 b, __m256i c, int d);
__m256i _mm256_maskz_ror_epi64(__mmask8 a, __m256i b, int c);
__m128d _mm_fixupimm_pd(__m128d a, __m128d b, __m128i c, int d);
__m128d _mm_mask_fixupimm_pd(__m128d a, __mmask8 b, __m128d c, __m128i d,
                             int e);
__m128d _mm_maskz_fixupimm_pd(__mmask8 a, __m128d b, __m128d c, __m128i d,
                              int e);
__m256d _mm256_fixupimm_pd(__m256d a, __m256d b, __m256i c, int d);
__m256d _mm256_mask_fixupimm_pd(__m256d a, __mmask8 b, __m256d c, __m256i d,
                                int e);
__m256d _mm256_maskz_fixupimm_pd(__mmask8 a, __m256d b, __m256d c, __m256i d,
                                 int e);
__m128 _mm_fixupimm_ps(__m128 a, __m128 b, __m128i c, int d);
__m128 _mm_mask_fixupimm_ps(__m128 a, __mmask8 b, __m128 c, __m128i d, int e);
__m128 _mm_maskz_fixupimm_ps(__mmask8 a, __m128 b, __m128 c, __m128i d, int e);
__m256 _mm256_fixupimm_ps(__m256 a, __m256 b, __m256i c, int d);
__m256 _mm256_mask_fixupimm_ps(__m256 a, __mmask8 b, __m256 c, __m256i d,
                               int e);
__m256 _mm256_maskz_fixupimm_ps(__mmask8 a, __m256 b, __m256 c, __m256i d,
                                int e);
__m128d _mm_mask_permute_pd(__m128d a, __mmask8 b, __m128d c, int d);
__m128d _mm_maskz_permute_pd(__mmask8 a, __m128d b, int c);
__m256d _mm256_mask_permute_pd(__m256d a, __mmask8 b, __m256d c, int d);
__m256d _mm256_maskz_permute_pd(__mmask8 a, __m256d b, int c);
__m128 _mm_mask_permute_ps(__m128 a, __mmask8 b, __m128 c, int d);
__m128 _mm_maskz_permute_ps(__mmask8 a, __m128 b, int c);
__m256 _mm256_mask_permute_ps(__m256 a, __mmask8 b, __m256 c, int d);
__m256 _mm256_maskz_permute_ps(__mmask8 a, __m256 b, int c);
__m128i _mm_ternarylogic_epi32(__m128i a, __m128i b, __m128i c, int d);
__m128i _mm_mask_ternarylogic_epi32(__m128i a, __mmask8 b, __m128i c, __m128i d,
                                    int e);
__m128i _mm_maskz_ternarylogic_epi32(__mmask8 a, __m128i b, __m128i c,
                                     __m128i d, int e);
__m256i _mm256_ternarylogic_epi32(__m256i a, __m256i b, __m256i c, int d);
__m256i _mm256_mask_ternarylogic_epi32(__m256i a, __mmask8 b, __m256i c,
                                       __m256i d, int e);
__m256i _mm256_maskz_ternarylogic_epi32(__mmask8 a, __m256i b, __m256i c,
                                        __m256i d, int e);
__m128i _mm_ternarylogic_epi64(__m128i a, __m128i b, __m128i c, int d);
__m128i _mm_mask_ternarylogic_epi64(__m128i a, __mmask8 b, __m128i c, __m128i d,
                                    int e);
__m128i _mm_maskz_ternarylogic_epi64(__mmask8 a, __m128i b, __m128i c,
                                     __m128i d, int e);
__m256i _mm256_ternarylogic_epi64(__m256i a, __m256i b, __m256i c, int d);
__m256i _mm256_mask_ternarylogic_epi64(__m256i a, __mmask8 b, __m256i c,
                                       __m256i d, int e);
__m256i _mm256_maskz_ternarylogic_epi64(__mmask8 a, __m256i b, __m256i c,
                                        __m256i d, int e);
__m256 _mm256_shuffle_f32x4(__m256 a, __m256 b, int c);
__m256 _mm256_mask_shuffle_f32x4(__m256 a, __mmask8 b, __m256 c, __m256 d,
                                 int e);
__m256 _mm256_maskz_shuffle_f32x4(__mmask8 a, __m256 b, __m256 c, int d);
__m256d _mm256_shuffle_f64x2(__m256d a, __m256d b, int c);
__m256d _mm256_mask_shuffle_f64x2(__m256d a, __mmask8 b, __m256d c, __m256d d,
                                  int e);
__m256d _mm256_maskz_shuffle_f64x2(__mmask8 a, __m256d b, __m256d c, int d);
__m256i _mm256_shuffle_i32x4(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shuffle_i32x4(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                  int e);
__m256i _mm256_maskz_shuffle_i32x4(__mmask8 a, __m256i b, __m256i c, int d);
__m256i _mm256_shuffle_i64x2(__m256i a, __m256i b, int c);
__m256i _mm256_mask_shuffle_i64x2(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                  int e);
__m256i _mm256_maskz_shuffle_i64x2(__mmask8 a, __m256i b, __m256i c, int d);
__m128d _mm_mask_shuffle_pd(__m128d a, __mmask8 b, __m128d c, __m128d d, int e);
__m128d _mm_maskz_shuffle_pd(__mmask8 a, __m128d b, __m128d c, int d);
__m256d _mm256_mask_shuffle_pd(__m256d a, __mmask8 b, __m256d c, __m256d d,
                               int e);
__m256d _mm256_maskz_shuffle_pd(__mmask8 a, __m256d b, __m256d c, int d);
__m128 _mm_mask_shuffle_ps(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_shuffle_ps(__mmask8 a, __m128 b, __m128 c, int d);
__m256 _mm256_mask_shuffle_ps(__m256 a, __mmask8 b, __m256 c, __m256 d, int e);
__m256 _mm256_maskz_shuffle_ps(__mmask8 a, __m256 b, __m256 c, int d);
__m128 _mm256_extractf32x4_ps(__m256 a, int b);
__m128 _mm256_mask_extractf32x4_ps(__m128 a, __mmask8 b, __m256 c, int d);
__m128 _mm256_maskz_extractf32x4_ps(__mmask8 a, __m256 b, int c);
__m128i _mm256_extracti32x4_epi32(__m256i a, int b);
__m128i _mm256_mask_extracti32x4_epi32(__m128i a, __mmask8 b, __m256i c, int d);
__m128i _mm256_maskz_extracti32x4_epi32(__mmask8 a, __m256i b, int c);
__m256 _mm256_insertf32x4(__m256 a, __m128 b, int c);
__m256 _mm256_mask_insertf32x4(__m256 a, __mmask8 b, __m256 c, __m128 d, int e);
__m256 _mm256_maskz_insertf32x4(__mmask8 a, __m256 b, __m128 c, int d);
__m256i _mm256_inserti32x4(__m256i a, __m128i b, int c);
__m256i _mm256_mask_inserti32x4(__m256i a, __mmask8 b, __m256i c, __m128i d,
                                int e);
__m256i _mm256_maskz_inserti32x4(__mmask8 a, __m256i b, __m128i c, int d);
__m128d _mm_getmant_pd(__m128d a, int b, int c);
__m128d _mm_mask_getmant_pd(__m128d a, __mmask8 b, __m128d c, int d, int e);
__m128d _mm_maskz_getmant_pd(__mmask8 a, __m128d b, int c, int d);
__m256d _mm256_getmant_pd(__m256d a, int b, int c);
__m256d _mm256_mask_getmant_pd(__m256d a, __mmask8 b, __m256d c, int d, int e);
__m256d _mm256_maskz_getmant_pd(__mmask8 a, __m256d b, int c, int d);
__m128 _mm_getmant_ps(__m128 a, int b, int c);
__m128 _mm_mask_getmant_ps(__m128 a, __mmask8 b, __m128 c, int d, int e);
__m128 _mm_maskz_getmant_ps(__mmask8 a, __m128 b, int c, int d);
__m256 _mm256_getmant_ps(__m256 a, int b, int c);
__m256 _mm256_mask_getmant_ps(__m256 a, __mmask8 b, __m256 c, int d, int e);
__m256 _mm256_maskz_getmant_ps(__mmask8 a, __m256 b, int c, int d);
__m256d _mm256_permutex_pd(__m256d a, int b);
__m256d _mm256_mask_permutex_pd(__m256d a, __mmask8 b, __m256d c, int d);
__m256d _mm256_maskz_permutex_pd(__mmask8 a, __m256d b, int c);
__m256i _mm256_permutex_epi64(__m256i a, int b);
__m256i _mm256_mask_permutex_epi64(__m256i a, __mmask8 b, __m256i c, int d);
__m256i _mm256_maskz_permutex_epi64(__mmask8 a, __m256i b, int c);
__m256 _mm256_permutexvar_ps(__m256i a, __m256 b);
__m256i _mm256_permutexvar_epi32(__m256i a, __m256i b);
__m128i _mm_alignr_epi32(__m128i a, __m128i b, int c);
__m128i _mm_mask_alignr_epi32(__m128i a, __mmask8 b, __m128i c, __m128i d,
                              int e);
__m128i _mm_maskz_alignr_epi32(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_alignr_epi32(__m256i a, __m256i b, int c);
__m256i _mm256_mask_alignr_epi32(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                 int e);
__m256i _mm256_maskz_alignr_epi32(__mmask8 a, __m256i b, __m256i c, int d);
__m128i _mm_alignr_epi64(__m128i a, __m128i b, int c);
__m128i _mm_mask_alignr_epi64(__m128i a, __mmask8 b, __m128i c, __m128i d,
                              int e);
__m128i _mm_maskz_alignr_epi64(__mmask8 a, __m128i b, __m128i c, int d);
__m256i _mm256_alignr_epi64(__m256i a, __m256i b, int c);
__m256i _mm256_mask_alignr_epi64(__m256i a, __mmask8 b, __m256i c, __m256i d,
                                 int e);
__m256i _mm256_maskz_alignr_epi64(__mmask8 a, __m256i b, __m256i c, int d);
__m256i _mm256_mask_shuffle_epi32(__m256i a, __mmask8 b, __m256i c, int d);
__m256i _mm256_maskz_shuffle_epi32(__mmask8 a, __m256i b, int c);
__m128i _mm_mask_shuffle_epi32(__m128i a, __mmask8 b, __m128i c, int d);
__m128i _mm_maskz_shuffle_epi32(__mmask8 a, __m128i b, int c);
__m128i _mm_mask_cvt_roundps_ph(__m128i a, __mmask8 b, __m128 c, int d);
__m128i _mm_maskz_cvt_roundps_ph(__mmask8 a, __m128 b, int c);
__m128i _mm256_mask_cvt_roundps_ph(__m128i a, __mmask8 b, __m256 c, int d);
__m128i _mm256_maskz_cvt_roundps_ph(__mmask8 a, __m256 b, int c);

# 894 "avx512vlintrin.h"
static inline __m256i _mm256_and_epi32(__m256i a, __m256i b) {
  return _mm256_and_si256(a, b);
}

static inline __m128i _mm_and_epi32(__m128i a, __m128i b) {
  return _mm_and_si128(a, b);
}

static inline __m256i _mm256_andnot_epi32(__m256i a, __m256i b) {
  return _mm256_andnot_si256(a, b);
}

static inline __m128i _mm_andnot_epi32(__m128i a, __m128i b) {
  return _mm_andnot_si128(a, b);
}

static inline __m256i _mm256_and_epi64(__m256i a, __m256i b) {
  return _mm256_and_si256(a, b);
}

static inline __m128i _mm_and_epi64(__m128i a, __m128i b) {
  return _mm_and_si128(a, b);
}

static inline __m256i _mm256_andnot_epi64(__m256i a, __m256i b) {
  return _mm256_andnot_si256(a, b);
}

static inline __m128i _mm_andnot_epi64(__m128i a, __m128i b) {
  return _mm_andnot_si128(a, b);
}

static inline void _mm_mask_compressstoreu_pd(void *p, __mmask8 mask,
                                              __m128d value) {
  __v2df lanes = (__v2df)value;
  int next = 0;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_compressstoreu_pd(void *p, __mmask8 mask,
                                                 __m256d value) {
  __v4df lanes = (__v4df)value;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_compressstoreu_epi64(void *p, __mmask8 mask,
                                                 __m128i value) {
  __v2di lanes = (__v2di)value;
  int next = 0;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_compressstoreu_epi64(void *p, __mmask8 mask,
                                                    __m256i value) {
  __v4di lanes = (__v4di)value;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_compressstoreu_ps(void *p, __mmask8 mask,
                                              __m128 value) {
  __v4sf lanes = (__v4sf)value;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_compressstoreu_ps(void *p, __mmask8 mask,
                                                 __m256 value) {
  __v8sf lanes = (__v8sf)value;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_compressstoreu_epi32(void *p, __mmask8 mask,
                                                 __m128i value) {
  __v4si lanes = (__v4si)value;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_compressstoreu_epi32(void *p, __mmask8 mask,
                                                    __m256i value) {
  __v8si lanes = (__v8si)value;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + next++ * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m128d _mm_mask_cvtps_pd(__m128d other, __mmask8 mask,
                                        __m128 a) {
  return _mm_mask_mov_pd(other, mask, _mm_cvtps_pd(a));
}

static inline __m256d _mm256_mask_cvtps_pd(__m256d other, __mmask8 mask,
                                           __m128 a) {
  return _mm256_mask_mov_pd(other, mask, _mm256_cvtps_pd(a));
}

static inline __m128 _mm_cvtepu32_ps(__m128i a) {
  return _mm512_castps512_ps128(_mm512_cvtepu32_ps(_mm512_castsi128_si512(a)));
}

static inline __m128 _mm_mask_cvtepu32_ps(__m128 other, __mmask8 mask,
                                          __m128i a) {
  return _mm_mask_mov_ps(other, mask, _mm_cvtepu32_ps(a));
}

static inline __m256 _mm256_cvtepu32_ps(__m256i a) {
  return _mm512_castps512_ps256(_mm512_cvtepu32_ps(_mm512_castsi256_si512(a)));
}

static inline __m256 _mm256_mask_cvtepu32_ps(__m256 other, __mmask8 mask,
                                             __m256i a) {
  return _mm256_mask_mov_ps(other, mask, _mm256_cvtepu32_ps(a));
}

static inline __m128d _mm_mask_expandloadu_pd(__m128d other, __mmask8 mask,
                                              const void *p) {
  __v2df result = (__v2df)other;
  int next = 0;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128d)result;
}

static inline __m256d _mm256_mask_expandloadu_pd(__m256d other, __mmask8 mask,
                                                 const void *p) {
  __v4df result = (__v4df)other;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256d)result;
}

static inline __m128i _mm_mask_expandloadu_epi64(__m128i other, __mmask8 mask,
                                                 const void *p) {
  __v2di result = (__v2di)other;
  int next = 0;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i
_mm256_mask_expandloadu_epi64(__m256i other, __mmask8 mask, const void *p) {
  __v4di result = (__v4di)other;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m128 _mm_mask_expandloadu_ps(__m128 other, __mmask8 mask,
                                             const void *p) {
  __v4sf result = (__v4sf)other;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128)result;
}

static inline __m256 _mm256_mask_expandloadu_ps(__m256 other, __mmask8 mask,
                                                const void *p) {
  __v8sf result = (__v8sf)other;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256)result;
}

static inline __m128i _mm_mask_expandloadu_epi32(__m128i other, __mmask8 mask,
                                                 const void *p) {
  __v4si result = (__v4si)other;
  int next = 0;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i
_mm256_mask_expandloadu_epi32(__m256i other, __mmask8 mask, const void *p) {
  __v8si result = (__v8si)other;
  int next = 0;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + next++ * sizeof lane,
                       sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m128i _mm_load_epi32(const void *p) {
  __m128i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m128i _mm_mask_load_epi32(__m128i other, __mmask8 mask,
                                          const void *p) {
  __v4si result = (__v4si)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i _mm256_load_epi32(const void *p) {
  __m256i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m256i _mm256_mask_load_epi32(__m256i other, __mmask8 mask,
                                             const void *p) {
  __v8si result = (__v8si)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline void _mm_store_epi32(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_store_epi32(void *p, __mmask8 mask, __m128i value) {
  __v4si lanes = (__v4si)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_store_epi32(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_mask_store_epi32(void *p, __mmask8 mask,
                                           __m256i value) {
  __v8si lanes = (__v8si)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m128i _mm_load_epi64(const void *p) {
  __m128i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m128i _mm_mask_load_epi64(__m128i other, __mmask8 mask,
                                          const void *p) {
  __v2di result = (__v2di)other;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i _mm256_load_epi64(const void *p) {
  __m256i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m256i _mm256_mask_load_epi64(__m256i other, __mmask8 mask,
                                             const void *p) {
  __v4di result = (__v4di)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline void _mm_store_epi64(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_store_epi64(void *p, __mmask8 mask, __m128i value) {
  __v2di lanes = (__v2di)value;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_store_epi64(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_mask_store_epi64(void *p, __mmask8 mask,
                                           __m256i value) {
  __v4di lanes = (__v4di)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline __m128d _mm_mask_load_pd(__m128d other, __mmask8 mask,
                                       const void *p) {
  __v2df result = (__v2df)other;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128d)result;
}

static inline __m256d _mm256_mask_load_pd(__m256d other, __mmask8 mask,
                                          const void *p) {
  __v4df result = (__v4df)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256d)result;
}

static inline __m128 _mm_mask_load_ps(__m128 other, __mmask8 mask,
                                      const void *p) {
  __v4sf result = (__v4sf)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128)result;
}

static inline __m256 _mm256_mask_load_ps(__m256 other, __mmask8 mask,
                                         const void *p) {
  __v8sf result = (__v8sf)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256)result;
}

static inline __m128i _mm_loadu_epi64(const void *p) {
  __m128i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m128i _mm_mask_loadu_epi64(__m128i other, __mmask8 mask,
                                           const void *p) {
  __v2di result = (__v2di)other;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i _mm256_loadu_epi64(const void *p) {
  __m256i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m256i _mm256_mask_loadu_epi64(__m256i other, __mmask8 mask,
                                              const void *p) {
  __v4di result = (__v4di)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m128i _mm_loadu_epi32(const void *p) {
  __m128i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m128i _mm_mask_loadu_epi32(__m128i other, __mmask8 mask,
                                           const void *p) {
  __v4si result = (__v4si)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128i)result;
}

static inline __m256i _mm256_loadu_epi32(const void *p) {
  __m256i value;
  __builtin_memcpy(&value, p, sizeof value);
  return value;
}

static inline __m256i _mm256_mask_loadu_epi32(__m256i other, __mmask8 mask,
                                              const void *p) {
  __v8si result = (__v8si)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256i)result;
}

static inline __m128d _mm_mask_loadu_pd(__m128d other, __mmask8 mask,
                                        const void *p) {
  __v2df result = (__v2df)other;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128d)result;
}

static inline __m256d _mm256_mask_loadu_pd(__m256d other, __mmask8 mask,
                                           const void *p) {
  __v4df result = (__v4df)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256d)result;
}

static inline __m128 _mm_mask_loadu_ps(__m128 other, __mmask8 mask,
                                       const void *p) {
  __v4sf result = (__v4sf)other;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m128)result;
}

static inline __m256 _mm256_mask_loadu_ps(__m256 other, __mmask8 mask,
                                          const void *p) {
  __v8sf result = (__v8sf)other;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane;
      __builtin_memcpy(&lane, (const char *)p + i * sizeof lane, sizeof lane);
      result[i] = lane;
    }
  }
  return (__m256)result;
}

static inline void _mm_mask_store_pd(void *p, __mmask8 mask, __m128d value) {
  __v2df lanes = (__v2df)value;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_store_pd(void *p, __mmask8 mask, __m256d value) {
  __v4df lanes = (__v4df)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_store_ps(void *p, __mmask8 mask, __m128 value) {
  __v4sf lanes = (__v4sf)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_store_ps(void *p, __mmask8 mask, __m256 value) {
  __v8sf lanes = (__v8sf)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_storeu_epi64(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_storeu_epi64(void *p, __mmask8 mask,
                                         __m128i value) {
  __v2di lanes = (__v2di)value;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_storeu_epi64(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_mask_storeu_epi64(void *p, __mmask8 mask,
                                            __m256i value) {
  __v4di lanes = (__v4di)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_storeu_epi32(void *p, __m128i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm_mask_storeu_epi32(void *p, __mmask8 mask,
                                         __m128i value) {
  __v4si lanes = (__v4si)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_storeu_epi32(void *p, __m256i value) {
  __builtin_memcpy(p, &value, sizeof value);
}

static inline void _mm256_mask_storeu_epi32(void *p, __mmask8 mask,
                                            __m256i value) {
  __v8si lanes = (__v8si)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_storeu_pd(void *p, __mmask8 mask, __m128d value) {
  __v2df lanes = (__v2df)value;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_storeu_pd(void *p, __mmask8 mask,
                                         __m256d value) {
  __v4df lanes = (__v4df)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_storeu_ps(void *p, __mmask8 mask, __m128 value) {
  __v4sf lanes = (__v4sf)value;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_storeu_ps(void *p, __mmask8 mask, __m256 value) {
  __v8sf lanes = (__v8sf)value;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtsepi32_storeu_epi8(void *p, __mmask8 mask,
                                                  __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtsepi32_epi8(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtsepi32_storeu_epi8(void *p, __mmask8 mask,
                                                     __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtsepi32_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtsepi32_storeu_epi16(void *p, __mmask8 mask,
                                                   __m128i value) {
  __v8hi lanes = (__v8hi)_mm_cvtsepi32_epi16(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtsepi32_storeu_epi16(void *p, __mmask8 mask,
                                                      __m256i value) {
  __v8hi lanes = (__v8hi)_mm256_cvtsepi32_epi16(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtsepi64_storeu_epi8(void *p, __mmask8 mask,
                                                  __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtsepi64_epi8(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtsepi64_storeu_epi8(void *p, __mmask8 mask,
                                                     __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtsepi64_epi8(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtsepi64_storeu_epi32(void *p, __mmask8 mask,
                                                   __m128i value) {
  __v4si lanes = (__v4si)_mm_cvtsepi64_epi32(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtsepi64_storeu_epi32(void *p, __mmask8 mask,
                                                      __m256i value) {
  __v4si lanes = (__v4si)_mm256_cvtsepi64_epi32(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtsepi64_storeu_epi16(void *p, __mmask8 mask,
                                                   __m128i value) {
  __v8hi lanes = (__v8hi)_mm_cvtsepi64_epi16(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtsepi64_storeu_epi16(void *p, __mmask8 mask,
                                                      __m256i value) {
  __v8hi lanes = (__v8hi)_mm256_cvtsepi64_epi16(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtusepi32_storeu_epi8(void *p, __mmask8 mask,
                                                   __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtusepi32_epi8(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtusepi32_storeu_epi8(void *p, __mmask8 mask,
                                                      __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtusepi32_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtusepi32_storeu_epi16(void *p, __mmask8 mask,
                                                    __m128i value) {
  __v8hi lanes = (__v8hi)_mm_cvtusepi32_epi16(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtusepi32_storeu_epi16(void *p, __mmask8 mask,
                                                       __m256i value) {
  __v8hi lanes = (__v8hi)_mm256_cvtusepi32_epi16(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtusepi64_storeu_epi8(void *p, __mmask8 mask,
                                                   __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtusepi64_epi8(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtusepi64_storeu_epi8(void *p, __mmask8 mask,
                                                      __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtusepi64_epi8(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtusepi64_storeu_epi32(void *p, __mmask8 mask,
                                                    __m128i value) {
  __v4si lanes = (__v4si)_mm_cvtusepi64_epi32(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtusepi64_storeu_epi32(void *p, __mmask8 mask,
                                                       __m256i value) {
  __v4si lanes = (__v4si)_mm256_cvtusepi64_epi32(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtusepi64_storeu_epi16(void *p, __mmask8 mask,
                                                    __m128i value) {
  __v8hi lanes = (__v8hi)_mm_cvtusepi64_epi16(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtusepi64_storeu_epi16(void *p, __mmask8 mask,
                                                       __m256i value) {
  __v8hi lanes = (__v8hi)_mm256_cvtusepi64_epi16(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtepi32_storeu_epi8(void *p, __mmask8 mask,
                                                 __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtepi32_epi8(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtepi32_storeu_epi8(void *p, __mmask8 mask,
                                                    __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtepi32_epi8(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtepi32_storeu_epi16(void *p, __mmask8 mask,
                                                  __m128i value) {
  __v8hi lanes = (__v8hi)_mm_cvtepi32_epi16(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtepi32_storeu_epi16(void *p, __mmask8 mask,
                                                     __m256i value) {
  __v8hi lanes = (__v8hi)_mm256_cvtepi32_epi16(value);
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtepi64_storeu_epi8(void *p, __mmask8 mask,
                                                 __m128i value) {
  __v16qi lanes = (__v16qi)_mm_cvtepi64_epi8(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtepi64_storeu_epi8(void *p, __mmask8 mask,
                                                    __m256i value) {
  __v16qi lanes = (__v16qi)_mm256_cvtepi64_epi8(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      char lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtepi64_storeu_epi32(void *p, __mmask8 mask,
                                                  __m128i value) {
  __v4si lanes = (__v4si)_mm_cvtepi64_epi32(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtepi64_storeu_epi32(void *p, __mmask8 mask,
                                                     __m256i value) {
  __v4si lanes = (__v4si)_mm256_cvtepi64_epi32(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_mask_cvtepi64_storeu_epi16(void *p, __mmask8 mask,
                                                  __m128i value) {
  __v8hi lanes = (__v8hi)_mm_cvtepi64_epi16(value);
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm256_mask_cvtepi64_storeu_epi16(void *p, __mmask8 mask,
                                                     __m256i value) {
  __v8hi lanes = (__v8hi)_mm256_cvtepi64_epi16(value);
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      short lane = lanes[i];
      __builtin_memcpy((char *)p + i * sizeof lane, &lane, sizeof lane);
    }
  }
}

static inline void _mm_i64scatter_pd(void *p, __m128i index, __m128d value,
                                     int scale) {
  __v2df lanes = (__v2df)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i64scatter_pd(void *p, __mmask8 mask, __m128i index,
                                          __m128d value, int scale) {
  __v2df lanes = (__v2df)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i64scatter_epi64(void *p, __m128i index, __m128i value,
                                        int scale) {
  __v2di lanes = (__v2di)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i64scatter_epi64(void *p, __mmask8 mask,
                                             __m128i index, __m128i value,
                                             int scale) {
  __v2di lanes = (__v2di)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i64scatter_pd(void *p, __m256i index, __m256d value,
                                        int scale) {
  __v4df lanes = (__v4df)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i64scatter_pd(void *p, __mmask8 mask,
                                             __m256i index, __m256d value,
                                             int scale) {
  __v4df lanes = (__v4df)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i64scatter_epi64(void *p, __m256i index,
                                           __m256i value, int scale) {
  __v4di lanes = (__v4di)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i64scatter_epi64(void *p, __mmask8 mask,
                                                __m256i index, __m256i value,
                                                int scale) {
  __v4di lanes = (__v4di)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i64scatter_ps(void *p, __m128i index, __m128 value,
                                     int scale) {
  __v4sf lanes = (__v4sf)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    float lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i64scatter_ps(void *p, __mmask8 mask, __m128i index,
                                          __m128 value, int scale) {
  __v4sf lanes = (__v4sf)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i64scatter_epi32(void *p, __m128i index, __m128i value,
                                        int scale) {
  __v4si lanes = (__v4si)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    int lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i64scatter_epi32(void *p, __mmask8 mask,
                                             __m128i index, __m128i value,
                                             int scale) {
  __v4si lanes = (__v4si)value;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i64scatter_ps(void *p, __m256i index, __m128 value,
                                        int scale) {
  __v4sf lanes = (__v4sf)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    float lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i64scatter_ps(void *p, __mmask8 mask,
                                             __m256i index, __m128 value,
                                             int scale) {
  __v4sf lanes = (__v4sf)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i64scatter_epi32(void *p, __m256i index,
                                           __m128i value, int scale) {
  __v4si lanes = (__v4si)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    int lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i64scatter_epi32(void *p, __mmask8 mask,
                                                __m256i index, __m128i value,
                                                int scale) {
  __v4si lanes = (__v4si)value;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i32scatter_pd(void *p, __m128i index, __m128d value,
                                     int scale) {
  __v2df lanes = (__v2df)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i32scatter_pd(void *p, __mmask8 mask, __m128i index,
                                          __m128d value, int scale) {
  __v2df lanes = (__v2df)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i32scatter_epi64(void *p, __m128i index, __m128i value,
                                        int scale) {
  __v2di lanes = (__v2di)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i32scatter_epi64(void *p, __mmask8 mask,
                                             __m128i index, __m128i value,
                                             int scale) {
  __v2di lanes = (__v2di)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i32scatter_pd(void *p, __m128i index, __m256d value,
                                        int scale) {
  __v4df lanes = (__v4df)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    double lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i32scatter_pd(void *p, __mmask8 mask,
                                             __m128i index, __m256d value,
                                             int scale) {
  __v4df lanes = (__v4df)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      double lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i32scatter_epi64(void *p, __m128i index,
                                           __m256i value, int scale) {
  __v4di lanes = (__v4di)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    long long lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i32scatter_epi64(void *p, __mmask8 mask,
                                                __m128i index, __m256i value,
                                                int scale) {
  __v4di lanes = (__v4di)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      long long lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i32scatter_ps(void *p, __m128i index, __m128 value,
                                     int scale) {
  __v4sf lanes = (__v4sf)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    float lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i32scatter_ps(void *p, __mmask8 mask, __m128i index,
                                          __m128 value, int scale) {
  __v4sf lanes = (__v4sf)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm_i32scatter_epi32(void *p, __m128i index, __m128i value,
                                        int scale) {
  __v4si lanes = (__v4si)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    int lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm_mask_i32scatter_epi32(void *p, __mmask8 mask,
                                             __m128i index, __m128i value,
                                             int scale) {
  __v4si lanes = (__v4si)value;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i32scatter_ps(void *p, __m256i index, __m256 value,
                                        int scale) {
  __v8sf lanes = (__v8sf)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    float lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i32scatter_ps(void *p, __mmask8 mask,
                                             __m256i index, __m256 value,
                                             int scale) {
  __v8sf lanes = (__v8sf)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      float lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline void _mm256_i32scatter_epi32(void *p, __m256i index,
                                           __m256i value, int scale) {
  __v8si lanes = (__v8si)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    int lane = lanes[i];
    __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                     sizeof lane);
  }
}

static inline void _mm256_mask_i32scatter_epi32(void *p, __mmask8 mask,
                                                __m256i index, __m256i value,
                                                int scale) {
  __v8si lanes = (__v8si)value;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    if (mask >> i & 1) {
      int lane = lanes[i];
      __builtin_memcpy((char *)p + (long long)indices[i] * scale, &lane,
                       sizeof lane);
    }
  }
}

static inline __m128d _mm_mmask_i64gather_pd(__m128d other, __mmask8 mask,
                                             __m128i index, const void *p,
                                             int scale) {
  __v2df result = {0}, others = (__v2df)other;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128d)result;
}

static inline __m128i _mm_mmask_i64gather_epi64(__m128i other, __mmask8 mask,
                                                __m128i index, const void *p,
                                                int scale) {
  __v2di result = {0}, others = (__v2di)other;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128i)result;
}

static inline __m256d _mm256_mmask_i64gather_pd(__m256d other, __mmask8 mask,
                                                __m256i index, const void *p,
                                                int scale) {
  __v4df result = {0}, others = (__v4df)other;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256d)result;
}

static inline __m256i _mm256_mmask_i64gather_epi64(__m256i other, __mmask8 mask,
                                                   __m256i index, const void *p,
                                                   int scale) {
  __v4di result = {0}, others = (__v4di)other;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256i)result;
}

static inline __m128 _mm_mmask_i64gather_ps(__m128 other, __mmask8 mask,
                                            __m128i index, const void *p,
                                            int scale) {
  __v4sf result = {0}, others = (__v4sf)other;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    float lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128)result;
}

static inline __m128i _mm_mmask_i64gather_epi32(__m128i other, __mmask8 mask,
                                                __m128i index, const void *p,
                                                int scale) {
  __v4si result = {0}, others = (__v4si)other;
  __v2di indices = (__v2di)index;
  for (int i = 0; i < 2; ++i) {
    int lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128i)result;
}

static inline __m128 _mm256_mmask_i64gather_ps(__m128 other, __mmask8 mask,
                                               __m256i index, const void *p,
                                               int scale) {
  __v4sf result = {0}, others = (__v4sf)other;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    float lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128)result;
}

static inline __m128i _mm256_mmask_i64gather_epi32(__m128i other, __mmask8 mask,
                                                   __m256i index, const void *p,
                                                   int scale) {
  __v4si result = {0}, others = (__v4si)other;
  __v4di indices = (__v4di)index;
  for (int i = 0; i < 4; ++i) {
    int lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128i)result;
}

static inline __m128d _mm_mmask_i32gather_pd(__m128d other, __mmask8 mask,
                                             __m128i index, const void *p,
                                             int scale) {
  __v2df result = {0}, others = (__v2df)other;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128d)result;
}

static inline __m128i _mm_mmask_i32gather_epi64(__m128i other, __mmask8 mask,
                                                __m128i index, const void *p,
                                                int scale) {
  __v2di result = {0}, others = (__v2di)other;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 2; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128i)result;
}

static inline __m256d _mm256_mmask_i32gather_pd(__m256d other, __mmask8 mask,
                                                __m128i index, const void *p,
                                                int scale) {
  __v4df result = {0}, others = (__v4df)other;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    double lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256d)result;
}

static inline __m256i _mm256_mmask_i32gather_epi64(__m256i other, __mmask8 mask,
                                                   __m128i index, const void *p,
                                                   int scale) {
  __v4di result = {0}, others = (__v4di)other;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    long long lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256i)result;
}

static inline __m128 _mm_mmask_i32gather_ps(__m128 other, __mmask8 mask,
                                            __m128i index, const void *p,
                                            int scale) {
  __v4sf result = {0}, others = (__v4sf)other;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    float lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128)result;
}

static inline __m128i _mm_mmask_i32gather_epi32(__m128i other, __mmask8 mask,
                                                __m128i index, const void *p,
                                                int scale) {
  __v4si result = {0}, others = (__v4si)other;
  __v4si indices = (__v4si)index;
  for (int i = 0; i < 4; ++i) {
    int lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m128i)result;
}

static inline __m256 _mm256_mmask_i32gather_ps(__m256 other, __mmask8 mask,
                                               __m256i index, const void *p,
                                               int scale) {
  __v8sf result = {0}, others = (__v8sf)other;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    float lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256)result;
}

static inline __m256i _mm256_mmask_i32gather_epi32(__m256i other, __mmask8 mask,
                                                   __m256i index, const void *p,
                                                   int scale) {
  __v8si result = {0}, others = (__v8si)other;
  __v8si indices = (__v8si)index;
  for (int i = 0; i < 8; ++i) {
    int lane = others[i];
    if (mask >> i & 1) {
      __builtin_memcpy(&lane, (const char *)p + (long long)indices[i] * scale,
                       sizeof lane);
    }
    result[i] = lane;
  }
  return (__m256i)result;
}

static inline __m128d _mm_maskz_cvtps_pd(__mmask8 mask, __m128 a) {
  return _mm_maskz_mov_pd(mask, _mm_cvtps_pd(a));
}

static inline __m256d _mm256_maskz_cvtps_pd(__mmask8 mask, __m128 a) {
  return _mm256_maskz_mov_pd(mask, _mm256_cvtps_pd(a));
}

static inline __m128 _mm_maskz_cvtepu32_ps(__mmask8 mask, __m128i a) {
  return _mm_maskz_mov_ps(mask, _mm_cvtepu32_ps(a));
}

static inline __m256 _mm256_maskz_cvtepu32_ps(__mmask8 mask, __m256i a) {
  return _mm256_maskz_mov_ps(mask, _mm256_cvtepu32_ps(a));
}

static inline __m128d _mm_maskz_expandloadu_pd(__mmask8 mask, const void *p) {
  return _mm_mask_expandloadu_pd(_mm_setzero_pd(), mask, p);
}

static inline __m256d _mm256_maskz_expandloadu_pd(__mmask8 mask,
                                                  const void *p) {
  return _mm256_mask_expandloadu_pd(_mm256_setzero_pd(), mask, p);
}

static inline __m128i _mm_maskz_expandloadu_epi64(__mmask8 mask,
                                                  const void *p) {
  return _mm_mask_expandloadu_epi64(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_expandloadu_epi64(__mmask8 mask,
                                                     const void *p) {
  return _mm256_mask_expandloadu_epi64(_mm256_setzero_si256(), mask, p);
}

static inline __m128 _mm_maskz_expandloadu_ps(__mmask8 mask, const void *p) {
  return _mm_mask_expandloadu_ps(_mm_setzero_ps(), mask, p);
}

static inline __m256 _mm256_maskz_expandloadu_ps(__mmask8 mask, const void *p) {
  return _mm256_mask_expandloadu_ps(_mm256_setzero_ps(), mask, p);
}

static inline __m128i _mm_maskz_expandloadu_epi32(__mmask8 mask,
                                                  const void *p) {
  return _mm_mask_expandloadu_epi32(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_expandloadu_epi32(__mmask8 mask,
                                                     const void *p) {
  return _mm256_mask_expandloadu_epi32(_mm256_setzero_si256(), mask, p);
}

static inline __m128i _mm_maskz_load_epi32(__mmask8 mask, const void *p) {
  return _mm_mask_load_epi32(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_load_epi32(__mmask8 mask, const void *p) {
  return _mm256_mask_load_epi32(_mm256_setzero_si256(), mask, p);
}

static inline __m128i _mm_maskz_load_epi64(__mmask8 mask, const void *p) {
  return _mm_mask_load_epi64(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_load_epi64(__mmask8 mask, const void *p) {
  return _mm256_mask_load_epi64(_mm256_setzero_si256(), mask, p);
}

static inline __m128d _mm_maskz_load_pd(__mmask8 mask, const void *p) {
  return _mm_mask_load_pd(_mm_setzero_pd(), mask, p);
}

static inline __m256d _mm256_maskz_load_pd(__mmask8 mask, const void *p) {
  return _mm256_mask_load_pd(_mm256_setzero_pd(), mask, p);
}

static inline __m128 _mm_maskz_load_ps(__mmask8 mask, const void *p) {
  return _mm_mask_load_ps(_mm_setzero_ps(), mask, p);
}

static inline __m256 _mm256_maskz_load_ps(__mmask8 mask, const void *p) {
  return _mm256_mask_load_ps(_mm256_setzero_ps(), mask, p);
}

static inline __m128i _mm_maskz_loadu_epi64(__mmask8 mask, const void *p) {
  return _mm_mask_loadu_epi64(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_loadu_epi64(__mmask8 mask, const void *p) {
  return _mm256_mask_loadu_epi64(_mm256_setzero_si256(), mask, p);
}

static inline __m128i _mm_maskz_loadu_epi32(__mmask8 mask, const void *p) {
  return _mm_mask_loadu_epi32(_mm_setzero_si128(), mask, p);
}

static inline __m256i _mm256_maskz_loadu_epi32(__mmask8 mask, const void *p) {
  return _mm256_mask_loadu_epi32(_mm256_setzero_si256(), mask, p);
}

static inline __m128d _mm_maskz_loadu_pd(__mmask8 mask, const void *p) {
  return _mm_mask_loadu_pd(_mm_setzero_pd(), mask, p);
}

static inline __m256d _mm256_maskz_loadu_pd(__mmask8 mask, const void *p) {
  return _mm256_mask_loadu_pd(_mm256_setzero_pd(), mask, p);
}

static inline __m128 _mm_maskz_loadu_ps(__mmask8 mask, const void *p) {
  return _mm_mask_loadu_ps(_mm_setzero_ps(), mask, p);
}

static inline __m256 _mm256_maskz_loadu_ps(__mmask8 mask, const void *p) {
  return _mm256_mask_loadu_ps(_mm256_setzero_ps(), mask, p);
}

#endif
