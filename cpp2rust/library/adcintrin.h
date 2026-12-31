// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions that Rust lacks, or that take pointers.
#ifndef CPP2RUST_LIBRARY_ADCINTRIN_H
#define CPP2RUST_LIBRARY_ADCINTRIN_H

#define _addcarry_u32 __clang_addcarry_u32
#define _subborrow_u32 __clang_subborrow_u32
#define _addcarry_u64 __clang_addcarry_u64
#define _subborrow_u64 __clang_subborrow_u64

#include_next <adcintrin.h>

#undef _addcarry_u32
#undef _subborrow_u32
#undef _addcarry_u64
#undef _subborrow_u64

#pragma GCC system_header

# 23 "adcintrin.h"
static inline unsigned char _addcarry_u32(unsigned char carry, unsigned int a,
                                          unsigned int b,
                                          unsigned int *result) {
  unsigned long long sum = (unsigned long long)a + b + (carry != 0);
  *result = (unsigned int)sum;
  return (unsigned char)(sum >> 32);
}

static inline unsigned char _subborrow_u32(unsigned char borrow, unsigned int a,
                                           unsigned int b,
                                           unsigned int *result) {
  unsigned long long difference = (unsigned long long)a - b - (borrow != 0);
  *result = (unsigned int)difference;
  return (difference >> 32) != 0;
}

static inline unsigned char _addcarry_u64(unsigned char carry,
                                          unsigned long long a,
                                          unsigned long long b,
                                          unsigned long long *result) {
  unsigned __int128 sum = (unsigned __int128)a + b + (carry != 0);
  *result = (unsigned long long)sum;
  return (unsigned char)(sum >> 64);
}

static inline unsigned char _subborrow_u64(unsigned char borrow,
                                           unsigned long long a,
                                           unsigned long long b,
                                           unsigned long long *result) {
  unsigned __int128 difference = (unsigned __int128)a - b - (borrow != 0);
  *result = (unsigned long long)difference;
  return (difference >> 64) != 0;
}

#endif
