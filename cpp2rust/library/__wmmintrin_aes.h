// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that take immediate values are macros, which are declared as
// functions for the converter, which calls those of Rust.
#ifndef CPP2RUST_LIBRARY_WMMINTRIN_AES_H
#define CPP2RUST_LIBRARY_WMMINTRIN_AES_H

#include_next <__wmmintrin_aes.h>

#undef _mm_aeskeygenassist_si128

#pragma GCC system_header

#ifdef __cplusplus
extern "C" {
#endif
__m128i _mm_aeskeygenassist_si128(__m128i a, int b);
#ifdef __cplusplus
}
#endif

#endif
