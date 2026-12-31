// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_POPCNTINTRIN_H
#define CPP2RUST_LIBRARY_POPCNTINTRIN_H

#define _mm_popcnt_u32 __clang_mm_popcnt_u32
#define _mm_popcnt_u64 __clang_mm_popcnt_u64

#include_next <popcntintrin.h>

#undef _mm_popcnt_u32
#undef _mm_popcnt_u64

#pragma GCC system_header

# 19 "popcntintrin.h"
static inline int _mm_popcnt_u32(unsigned int a) {
  return __builtin_popcount(a);
}

static inline long long _mm_popcnt_u64(unsigned long long a) {
  return __builtin_popcountll(a);
}

#endif
