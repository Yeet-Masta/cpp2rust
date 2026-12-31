// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_BMI2INTRIN_H
#define CPP2RUST_LIBRARY_BMI2INTRIN_H

#define _mulx_u32 __clang_mulx_u32
#define _mulx_u64 __clang_mulx_u64

#include_next <bmi2intrin.h>

#undef _mulx_u32
#undef _mulx_u64

#pragma GCC system_header

# 19 "bmi2intrin.h"
static inline unsigned int _mulx_u32(unsigned int a, unsigned int b,
                                     unsigned int *high) {
  unsigned long long product = (unsigned long long)a * b;
  *high = (unsigned int)(product >> 32);
  return (unsigned int)product;
}

static inline unsigned long long _mulx_u64(unsigned long long a,
                                           unsigned long long b,
                                           unsigned long long *high) {
  unsigned __int128 product = (unsigned __int128)a * b;
  *high = (unsigned long long)(product >> 64);
  return (unsigned long long)product;
}

#endif
