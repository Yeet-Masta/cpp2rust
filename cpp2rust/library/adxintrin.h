// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_ADXINTRIN_H
#define CPP2RUST_LIBRARY_ADXINTRIN_H

#define _addcarryx_u32 __clang_addcarryx_u32
#define _addcarryx_u64 __clang_addcarryx_u64

#include_next <adxintrin.h>

#undef _addcarryx_u32
#undef _addcarryx_u64

#pragma GCC system_header

# 19 "adxintrin.h"
static inline unsigned char _addcarryx_u32(unsigned char carry, unsigned int a,
                                           unsigned int b,
                                           unsigned int *result) {
  return _addcarry_u32(carry, a, b, result);
}

static inline unsigned char _addcarryx_u64(unsigned char carry,
                                           unsigned long long a,
                                           unsigned long long b,
                                           unsigned long long *result) {
  return _addcarry_u64(carry, a, b, result);
}

#endif
