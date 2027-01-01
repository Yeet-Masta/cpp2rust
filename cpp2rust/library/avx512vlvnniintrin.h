// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_AVX512VLVNNIINTRIN_H
#define CPP2RUST_LIBRARY_AVX512VLVNNIINTRIN_H

#include_next <avx512vlvnniintrin.h>

#undef _mm256_dpbusd_epi32
#undef _mm256_dpbusds_epi32
#undef _mm256_dpwssd_epi32
#undef _mm256_dpwssds_epi32
#undef _mm_dpbusd_epi32
#undef _mm_dpbusds_epi32
#undef _mm_dpwssd_epi32
#undef _mm_dpwssds_epi32

#pragma GCC system_header

__m256i _mm256_dpbusd_epi32(__m256i a, __m256i b, __m256i c);
__m256i _mm256_dpbusds_epi32(__m256i a, __m256i b, __m256i c);
__m256i _mm256_dpwssd_epi32(__m256i a, __m256i b, __m256i c);
__m256i _mm256_dpwssds_epi32(__m256i a, __m256i b, __m256i c);
__m128i _mm_dpbusd_epi32(__m128i a, __m128i b, __m128i c);
__m128i _mm_dpbusds_epi32(__m128i a, __m128i b, __m128i c);
__m128i _mm_dpwssd_epi32(__m128i a, __m128i b, __m128i c);
__m128i _mm_dpwssds_epi32(__m128i a, __m128i b, __m128i c);

#endif
