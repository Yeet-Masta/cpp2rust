// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers, and those that are
// macros, as they take immediate values.
#ifndef CPP2RUST_LIBRARY_VPCLMULQDQINTRIN_H
#define CPP2RUST_LIBRARY_VPCLMULQDQINTRIN_H

#include_next <vpclmulqdqintrin.h>

#undef _mm256_clmulepi64_epi128
#undef _mm512_clmulepi64_epi128

#pragma GCC system_header

__m256i _mm256_clmulepi64_epi128(__m256i a, __m256i b, int c);
__m512i _mm512_clmulepi64_epi128(__m512i a, __m512i b, int c);

#endif
