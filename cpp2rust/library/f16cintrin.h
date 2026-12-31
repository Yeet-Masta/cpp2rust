// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust. Those that take
// pointers, or that Rust lacks, are defined here.
#ifndef CPP2RUST_LIBRARY_F16CINTRIN_H
#define CPP2RUST_LIBRARY_F16CINTRIN_H

#define _cvtsh_ss __clang_cvtsh_ss

#include_next <f16cintrin.h>

#undef _cvtsh_ss
#undef _mm_cvtps_ph
#undef _mm256_cvtps_ph

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m128i _mm_cvtps_ph(__m128 a, int b);
__m128i _mm256_cvtps_ph(__m256 a, int b);
#ifdef __cplusplus
}
#endif

# 30 "f16cintrin.h"
static inline float _cvtsh_ss(unsigned short a) {
  return _mm_cvtss_f32(_mm_cvtph_ps(_mm_cvtsi32_si128(a)));
}

#endif
