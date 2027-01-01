// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VLDQINTRIN_H
#define CPP2RUST_LIBRARY_AVX512VLDQINTRIN_H

#include_next <avx512vldqintrin.h>

#undef _mm_range_pd
#undef _mm_mask_range_pd
#undef _mm_maskz_range_pd
#undef _mm256_range_pd
#undef _mm256_mask_range_pd
#undef _mm256_maskz_range_pd
#undef _mm_range_ps
#undef _mm_mask_range_ps
#undef _mm_maskz_range_ps
#undef _mm256_range_ps
#undef _mm256_mask_range_ps
#undef _mm256_maskz_range_ps
#undef _mm_reduce_pd
#undef _mm_mask_reduce_pd
#undef _mm_maskz_reduce_pd
#undef _mm256_reduce_pd
#undef _mm256_mask_reduce_pd
#undef _mm256_maskz_reduce_pd
#undef _mm_reduce_ps
#undef _mm_mask_reduce_ps
#undef _mm_maskz_reduce_ps
#undef _mm256_reduce_ps
#undef _mm256_mask_reduce_ps
#undef _mm256_maskz_reduce_ps
#undef _mm256_extractf64x2_pd
#undef _mm256_mask_extractf64x2_pd
#undef _mm256_maskz_extractf64x2_pd
#undef _mm256_extracti64x2_epi64
#undef _mm256_mask_extracti64x2_epi64
#undef _mm256_maskz_extracti64x2_epi64
#undef _mm256_insertf64x2
#undef _mm256_mask_insertf64x2
#undef _mm256_maskz_insertf64x2
#undef _mm256_inserti64x2
#undef _mm256_mask_inserti64x2
#undef _mm256_maskz_inserti64x2
#undef _mm_mask_fpclass_pd_mask
#undef _mm_fpclass_pd_mask
#undef _mm256_mask_fpclass_pd_mask
#undef _mm256_fpclass_pd_mask
#undef _mm_mask_fpclass_ps_mask
#undef _mm_fpclass_ps_mask
#undef _mm256_mask_fpclass_ps_mask
#undef _mm256_fpclass_ps_mask

#pragma GCC system_header

__m128d _mm_range_pd(__m128d a, __m128d b, int c);
__m128d _mm_mask_range_pd(__m128d a, __mmask8 b, __m128d c, __m128d d, int e);
__m128d _mm_maskz_range_pd(__mmask8 a, __m128d b, __m128d c, int d);
__m256d _mm256_range_pd(__m256d a, __m256d b, int c);
__m256d _mm256_mask_range_pd(__m256d a, __mmask8 b, __m256d c, __m256d d,
                             int e);
__m256d _mm256_maskz_range_pd(__mmask8 a, __m256d b, __m256d c, int d);
__m128 _mm_range_ps(__m128 a, __m128 b, int c);
__m128 _mm_mask_range_ps(__m128 a, __mmask8 b, __m128 c, __m128 d, int e);
__m128 _mm_maskz_range_ps(__mmask8 a, __m128 b, __m128 c, int d);
__m256 _mm256_range_ps(__m256 a, __m256 b, int c);
__m256 _mm256_mask_range_ps(__m256 a, __mmask8 b, __m256 c, __m256 d, int e);
__m256 _mm256_maskz_range_ps(__mmask8 a, __m256 b, __m256 c, int d);
__m128d _mm_reduce_pd(__m128d a, int b);
__m128d _mm_mask_reduce_pd(__m128d a, __mmask8 b, __m128d c, int d);
__m128d _mm_maskz_reduce_pd(__mmask8 a, __m128d b, int c);
__m256d _mm256_reduce_pd(__m256d a, int b);
__m256d _mm256_mask_reduce_pd(__m256d a, __mmask8 b, __m256d c, int d);
__m256d _mm256_maskz_reduce_pd(__mmask8 a, __m256d b, int c);
__m128 _mm_reduce_ps(__m128 a, int b);
__m128 _mm_mask_reduce_ps(__m128 a, __mmask8 b, __m128 c, int d);
__m128 _mm_maskz_reduce_ps(__mmask8 a, __m128 b, int c);
__m256 _mm256_reduce_ps(__m256 a, int b);
__m256 _mm256_mask_reduce_ps(__m256 a, __mmask8 b, __m256 c, int d);
__m256 _mm256_maskz_reduce_ps(__mmask8 a, __m256 b, int c);
__m128d _mm256_extractf64x2_pd(__m256d a, int b);
__m128d _mm256_mask_extractf64x2_pd(__m128d a, __mmask8 b, __m256d c, int d);
__m128d _mm256_maskz_extractf64x2_pd(__mmask8 a, __m256d b, int c);
__m128i _mm256_extracti64x2_epi64(__m256i a, int b);
__m128i _mm256_mask_extracti64x2_epi64(__m128i a, __mmask8 b, __m256i c, int d);
__m128i _mm256_maskz_extracti64x2_epi64(__mmask8 a, __m256i b, int c);
__m256d _mm256_insertf64x2(__m256d a, __m128d b, int c);
__m256d _mm256_mask_insertf64x2(__m256d a, __mmask8 b, __m256d c, __m128d d,
                                int e);
__m256d _mm256_maskz_insertf64x2(__mmask8 a, __m256d b, __m128d c, int d);
__m256i _mm256_inserti64x2(__m256i a, __m128i b, int c);
__m256i _mm256_mask_inserti64x2(__m256i a, __mmask8 b, __m256i c, __m128i d,
                                int e);
__m256i _mm256_maskz_inserti64x2(__mmask8 a, __m256i b, __m128i c, int d);
__mmask8 _mm_mask_fpclass_pd_mask(__mmask8 a, __m128d b, int c);
__mmask8 _mm_fpclass_pd_mask(__m128d a, int b);
__mmask8 _mm256_mask_fpclass_pd_mask(__mmask8 a, __m256d b, int c);
__mmask8 _mm256_fpclass_pd_mask(__m256d a, int b);
__mmask8 _mm_mask_fpclass_ps_mask(__mmask8 a, __m128 b, int c);
__mmask8 _mm_fpclass_ps_mask(__m128 a, int b);
__mmask8 _mm256_mask_fpclass_ps_mask(__mmask8 a, __m256 b, int c);
__mmask8 _mm256_fpclass_ps_mask(__m256 a, int b);

#endif
