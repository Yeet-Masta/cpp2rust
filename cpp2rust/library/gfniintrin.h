// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_GFNIINTRIN_H
#define CPP2RUST_LIBRARY_GFNIINTRIN_H

#include_next <gfniintrin.h>

#undef _mm_gf2p8affineinv_epi64_epi8
#undef _mm_gf2p8affine_epi64_epi8
#undef _mm256_gf2p8affineinv_epi64_epi8
#undef _mm256_gf2p8affine_epi64_epi8
#undef _mm512_gf2p8affineinv_epi64_epi8
#undef _mm512_mask_gf2p8affineinv_epi64_epi8
#undef _mm512_maskz_gf2p8affineinv_epi64_epi8
#undef _mm512_gf2p8affine_epi64_epi8
#undef _mm512_mask_gf2p8affine_epi64_epi8
#undef _mm512_maskz_gf2p8affine_epi64_epi8
#undef _mm_mask_gf2p8affineinv_epi64_epi8
#undef _mm_maskz_gf2p8affineinv_epi64_epi8
#undef _mm256_mask_gf2p8affineinv_epi64_epi8
#undef _mm256_maskz_gf2p8affineinv_epi64_epi8
#undef _mm_mask_gf2p8affine_epi64_epi8
#undef _mm_maskz_gf2p8affine_epi64_epi8
#undef _mm256_mask_gf2p8affine_epi64_epi8
#undef _mm256_maskz_gf2p8affine_epi64_epi8

#pragma GCC system_header

__m128i _mm_gf2p8affineinv_epi64_epi8(__m128i a, __m128i b, int c);
__m128i _mm_gf2p8affine_epi64_epi8(__m128i a, __m128i b, int c);
__m256i _mm256_gf2p8affineinv_epi64_epi8(__m256i a, __m256i b, int c);
__m256i _mm256_gf2p8affine_epi64_epi8(__m256i a, __m256i b, int c);
__m512i _mm512_gf2p8affineinv_epi64_epi8(__m512i a, __m512i b, int c);
__m512i _mm512_mask_gf2p8affineinv_epi64_epi8(__m512i a, __mmask64 b, __m512i c,
                                              __m512i d, int e);
__m512i _mm512_maskz_gf2p8affineinv_epi64_epi8(__mmask64 a, __m512i b,
                                               __m512i c, int d);
__m512i _mm512_gf2p8affine_epi64_epi8(__m512i a, __m512i b, int c);
__m512i _mm512_mask_gf2p8affine_epi64_epi8(__m512i a, __mmask64 b, __m512i c,
                                           __m512i d, int e);
__m512i _mm512_maskz_gf2p8affine_epi64_epi8(__mmask64 a, __m512i b, __m512i c,
                                            int d);
__m128i _mm_mask_gf2p8affineinv_epi64_epi8(__m128i a, __mmask16 b, __m128i c,
                                           __m128i d, int e);
__m128i _mm_maskz_gf2p8affineinv_epi64_epi8(__mmask16 a, __m128i b, __m128i c,
                                            int d);
__m256i _mm256_mask_gf2p8affineinv_epi64_epi8(__m256i a, __mmask32 b, __m256i c,
                                              __m256i d, int e);
__m256i _mm256_maskz_gf2p8affineinv_epi64_epi8(__mmask32 a, __m256i b,
                                               __m256i c, int d);
__m128i _mm_mask_gf2p8affine_epi64_epi8(__m128i a, __mmask16 b, __m128i c,
                                        __m128i d, int e);
__m128i _mm_maskz_gf2p8affine_epi64_epi8(__mmask16 a, __m128i b, __m128i c,
                                         int d);
__m256i _mm256_mask_gf2p8affine_epi64_epi8(__m256i a, __mmask32 b, __m256i c,
                                           __m256i d, int e);
__m256i _mm256_maskz_gf2p8affine_epi64_epi8(__mmask32 a, __m256i b, __m256i c,
                                            int d);

#endif
